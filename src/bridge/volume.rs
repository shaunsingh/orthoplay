//! Per-room volume state, owned exclusively by the mailbox worker.
use super::{Anchor, Bridge, CmdResult, Coordinator, EXT_SPLIT_IDLE, SyncCmd, Topology};
use super::{get_player_volume, player_target, set_player_volume, snapshot_group_volume};
use rayon::prelude::*;
use std::collections::HashMap;
use std::time::Instant;

#[derive(Default)]
struct Room {
    anchor: Option<Anchor>,
    saved: Option<Anchor>,
    last: u8,
    pending: Option<u8>,
}

impl Room {
    fn changed(&self, value: u8) -> bool {
        self.last != value && self.pending != Some(value)
    }
}

#[derive(Clone, Copy)]
enum Target {
    Scale,
    Match,
    Restore,
}

#[derive(Default)]
pub(super) struct Mixer {
    rooms: HashMap<String, Room>,
    locked: bool,
    previous: Option<(u8, Instant)>,
}

impl Mixer {
    // A changed room can flatten out at the master level. Only replace a saved
    // split with another actual split, never with our own rounded output.
    fn observe(&mut self, master: u8, live: &[(&str, u8)], reconnect: bool) {
        let changed = |(origin, value): &(&str, u8)| {
            self.rooms.get(*origin).is_none_or(|r| r.changed(*value))
        };
        let external = live.iter().any(changed);
        let rebase = reconnect
            && ((self.locked && external) || self.previous.is_none_or(|(v, _)| v != master));
        if reconnect && external {
            self.locked = false;
        }
        let save = (1..100).contains(&master)
            && (external || rebase)
            && live.iter().any(|&(_, v)| v != master);

        for &(origin, value) in live {
            let room = self.rooms.entry(origin.to_owned()).or_default();
            if room.anchor.is_none() || (!self.locked && (rebase || room.changed(value))) {
                // A silent room should wake on the first upward tick.
                room.anchor = Some(Anchor {
                    o0: if value == 0 { 0 } else { master },
                    s0: value,
                });
            }
            if !self.locked && save {
                room.saved = room.anchor;
            }
            room.last = value;
            room.pending = None;
        }
    }

    pub(super) fn command(&mut self, bridge: &Bridge, cmd: SyncCmd) -> Result<CmdResult, String> {
        let topo = bridge.discover()?;
        // A lock overwrites the rooms' live settings. Get the complete split
        // before changing anything, including the remembered levels.
        let live: Vec<_> = topo
            .players
            .par_iter()
            .map(|p| {
                get_player_volume(&bridge.agent, &p.origin).map(|value| (p.origin.as_str(), value))
            })
            .collect::<Result<_, _>>()?;
        let result = self.transition(&topo, cmd, &live, |origin, value| {
            set_player_volume(&bridge.agent, origin, value)
        })?;
        // Refresh the grouped AirPlay slider after changing individual rooms.
        if !matches!(cmd, SyncCmd::Anchor(_)) && topo.players.len() > topo.coordinators.len() {
            topo.coordinators.par_iter().for_each(|c| {
                let _ = snapshot_group_volume(&bridge.agent, &c.origin);
            });
        }
        Ok(result)
    }

    fn transition(
        &mut self,
        topo: &Topology,
        cmd: SyncCmd,
        live: &[(&str, u8)],
        write: impl Fn(&str, u8) -> Result<(), String> + Sync,
    ) -> Result<CmdResult, String> {
        let v = match cmd {
            SyncCmd::Anchor(v) | SyncCmd::Lock(v) | SyncCmd::Unlock(v) => v,
        };
        self.observe(v, live, matches!(cmd, SyncCmd::Anchor(_)));
        if !matches!(cmd, SyncCmd::Anchor(_)) {
            let lock = matches!(cmd, SyncCmd::Lock(_));
            let target = if lock { Target::Match } else { Target::Restore };
            self.send(&topo.players, v, target, &write)
                .or_else(|_| self.send(&topo.players, v, target, &write))?;
            self.locked = lock;
            if !lock {
                for room in self.rooms.values_mut() {
                    room.anchor = room.saved.or(room.anchor);
                }
            }
        }
        self.previous = Some((v, Instant::now()));
        let players = topo
            .players
            .iter()
            .map(|p| (p.name.clone(), self.rooms[&p.origin].last))
            .collect();
        Ok(CmdResult {
            locked: self.locked,
            groups: topo.coordinators.len(),
            players,
        })
    }

    fn send(
        &mut self,
        players: &[Coordinator],
        v: u8,
        mode: Target,
        write: impl Fn(&str, u8) -> Result<(), String> + Sync,
    ) -> Result<(), String> {
        let results: Vec<_> = players
            .par_iter()
            .filter_map(|p| {
                let room = self.rooms.get(&p.origin)?;
                let target = match mode {
                    Target::Match => v,
                    Target::Scale => player_target(room.anchor, false, v),
                    Target::Restore => player_target(room.saved.or(room.anchor), false, v),
                };
                (room.pending.is_some() || room.last != target)
                    .then(|| (p.origin.as_str(), target, write(&p.origin, target)))
            })
            .collect();
        // Finish the entire fanout and record each acknowledgement, even if a
        // peer failed. Retrying the plan will only contact outstanding rooms.
        let mut status = Ok(());
        for (origin, target, result) in results {
            let room = self.rooms.get_mut(origin).expect("planned room");
            match result {
                Ok(()) => {
                    room.last = target;
                    room.pending = None;
                }
                Err(error) => {
                    room.pending = Some(target);
                    status = Err(error);
                }
            }
        }
        status
    }

    pub(super) fn volume(
        &mut self,
        bridge: &Bridge,
        v: u8,
        prev: Option<u8>,
    ) -> Result<(), String> {
        let mut idle = self
            .previous
            .is_none_or(|(_, t)| t.elapsed() >= EXT_SPLIT_IDLE);
        let master = prev.or(self.previous.map(|(value, _)| value)).unwrap_or(v);
        let result = bridge.fanout(|topo: &Topology| {
            let live: Vec<_> = topo
                .players
                .par_iter()
                .filter(|p| (!self.locked && idle) || !self.rooms.contains_key(&p.origin))
                .filter_map(|p| {
                    get_player_volume(&bridge.agent, &p.origin)
                        .ok()
                        .map(|value| (p.origin.as_str(), value))
                })
                .collect();
            self.observe(master, &live, false);
            idle = false;
            let mode = if self.locked {
                Target::Match
            } else {
                Target::Scale
            };
            self.send(&topo.players, v, mode, |origin, value| {
                set_player_volume(&bridge.agent, origin, value)
            })?;
            if topo
                .players
                .iter()
                .any(|p| !self.rooms.contains_key(&p.origin))
            {
                return Err("missing initial room volume".to_owned());
            }
            Ok(())
        });
        self.previous = Some((v, Instant::now()));
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    fn household() -> Topology {
        let players = ["a", "b"]
            .map(|id| Coordinator {
                name: id.into(),
                origin: id.into(),
            })
            .to_vec();
        Topology {
            coordinators: vec![players[0].clone()],
            players,
        }
    }

    #[test]
    fn flat_master_does_not_replace_uniform_sonos_offset() {
        let topo = household();
        let mut mixer = Mixer::default();
        mixer.observe(22, &[("a", 16), ("b", 28)], false);
        mixer.observe(22, &[("a", 30), ("b", 30)], false);
        let flat = &[("a", 22), ("b", 22)];
        mixer
            .transition(&topo, SyncCmd::Lock(22), flat, |_, _| {
                Err("redundant write".into())
            })
            .unwrap();
        let restored = mixer
            .transition(&topo, SyncCmd::Unlock(22), flat, |_, _| Ok(()))
            .unwrap();
        assert_eq!(restored.players, [("a".into(), 30), ("b".into(), 30)]);
    }
    #[test]
    fn reconnect_and_endpoints_do_not_erase_saved_split() {
        let topo = household();
        let mut mixer = Mixer::default();
        let mut command = |cmd, a, b| {
            mixer
                .transition(&topo, cmd, &[("a", a), ("b", b)], |_, _| Ok(()))
                .unwrap()
        };
        command(SyncCmd::Anchor(22), 16, 28);
        command(SyncCmd::Lock(22), 16, 28);
        assert!(command(SyncCmd::Anchor(22), 22, 22).locked);
        command(SyncCmd::Unlock(0), 0, 0);
        command(SyncCmd::Anchor(0), 0, 0);
        command(SyncCmd::Lock(100), 100, 100);
        let restored = command(SyncCmd::Unlock(22), 22, 22);
        assert_eq!(restored.players, [("a".into(), 16), ("b".into(), 28)]);
        assert!(!restored.locked);
    }

    #[test]
    fn partial_lock_retries_only_unacknowledged_room_and_preserves_split() {
        let topo = household();
        let mut mixer = Mixer::default();
        let attempts = Mutex::new(Vec::new());
        let result = mixer.transition(
            &topo,
            SyncCmd::Lock(30),
            &[("a", 15), ("b", 45)],
            |origin, _| {
                attempts.lock().unwrap().push(origin.to_owned());
                if origin == "a" {
                    Ok(())
                } else {
                    Err("unavailable".into())
                }
            },
        );
        assert!(result.is_err());
        assert!(!mixer.locked);
        let mut calls = attempts.into_inner().unwrap();
        calls.sort();
        assert_eq!(calls, ["a", "b", "b"]);
        mixer
            .transition(&topo, SyncCmd::Lock(30), &[("a", 30), ("b", 45)], |_, _| {
                Ok(())
            })
            .unwrap();
        let restored = mixer
            .transition(
                &topo,
                SyncCmd::Unlock(30),
                &[("a", 30), ("b", 30)],
                |_, _| Ok(()),
            )
            .unwrap();
        assert_eq!(restored.players, [("a".into(), 15), ("b".into(), 45)]);
    }

    #[test]
    fn partial_idle_sample_and_new_room_do_not_rebase_other_rooms() {
        let mut mixer = Mixer::default();
        mixer.observe(22, &[("a", 16), ("b", 28)], false);
        mixer.observe(22, &[("a", 12)], false);
        mixer.observe(30, &[("c", 18)], false);
        assert_eq!(mixer.rooms["a"].saved, Some(Anchor { o0: 22, s0: 12 }));
        assert_eq!(mixer.rooms["b"].saved, Some(Anchor { o0: 22, s0: 28 }));
        assert_eq!(mixer.rooms["c"].saved, Some(Anchor { o0: 30, s0: 18 }));
    }
}
