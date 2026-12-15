// Run the compiled relay against two grouped loopback players, without SSDP.
const assert = require("node:assert/strict");
const { spawn } = require("node:child_process");
const { once } = require("node:events");
const { createServer } = require("node:http");
const { createInterface } = require("node:readline");
const { test } = require("node:test");

test(
  "grouped rooms: anchor, scale, lock, restore, mute and partial DSP support",
  { timeout: 10000 },
  async (t) => {
    const levels = [20, 40];
    const origins = [];
    const muted = Promise.withResolvers();
    const scaled = levels.map(() => Promise.withResolvers());
    function topology() {
      const members = origins.map(
        (url, i) =>
          `<ZoneGroupMember UUID="R${i}" Location="${url}/device.xml" ZoneName="Room ${i}"/>`,
      );
      const xml = `<ZoneGroup Coordinator="R0">${members.join("")}</ZoneGroup>`;
      return `<ZoneGroupState>${xml.replaceAll("<", "&lt;").replaceAll(">", "&gt;")}</ZoneGroupState>`;
    }
    for (const i of levels.keys()) {
      const server = createServer(async (req, res) => {
        let body = "";
        for await (const chunk of req) body += chunk;
        const action = req.headers.soapaction.split("#")[1].replaceAll('"', "");
        switch (action) {
          case "GetZoneGroupState":
            return res.end(topology());
          case "GetVolume":
            return res.end(`<CurrentVolume>${levels[i]}</CurrentVolume>`);
          case "SetVolume":
            levels[i] = Number(body.match(/<DesiredVolume>(\d+)</)[1]);
            scaled[i].resolve(levels[i]);
            break;
          case "SetGroupMute":
            muted.resolve([i, body.includes("<DesiredMute>1</DesiredMute>")]);
            break;
          case "SnapshotGroupVolume":
            break;
          case "GetLoudness":
            return res.end(`<CurrentLoudness>${i}</CurrentLoudness>`);
          case "GetRoomCalibrationStatus":
            if (i === 0) return res.end("<RoomCalibrationEnabled>1</RoomCalibrationEnabled>");
            res.statusCode = 500;
            break;
          default:
            throw Error(action);
        }
        res.end("<Response/>");
      });
      server.listen(0, "127.0.0.1");
      t.after(() => server.close());
      await once(server, "listening");
      origins.push(`http://127.0.0.1:${server.address().port}`);
    }
    const bridge = spawn("target/release/orthoplay", [
      "bridge",
      "--bind",
      "127.0.0.1:0",
      "--sonos",
      origins[0],
    ]);
    t.after(() => bridge.kill());
    const lines = createInterface({ input: bridge.stderr });
    const [ready] = await once(lines, "line");
    const url = ready.match(/http:\/\/127\.0\.0\.1:\d+/)[0];
    async function call(endpoint, body) {
      const response = await fetch(
        `${url}/sonos/${endpoint}`,
        body === undefined ? {} : { method: "POST", body },
      );
      const state = await response.json();
      assert.equal(response.status, 200, state.error);
      return state;
    }
    const start = await call("sync", "30");
    assert.equal(start.groups, 1);
    assert.deepEqual(
      start.players.map((p) => p.volume),
      [20, 40],
    );
    await call("volume", "v:15:30");
    assert.deepEqual(await Promise.all(scaled.map((s) => s.promise)), [10, 20]);
    assert.equal((await call("lock", "30")).locked, true);
    assert.deepEqual(levels, [30, 30]);
    assert.equal((await call("unlock", "30")).locked, false);
    assert.deepEqual(levels, [20, 40]);
    await call("mute", "1");
    assert.deepEqual(await muted.promise, [0, true]);
    const dsp = await call("dsp");
    assert.deepEqual(dsp.loudness, { on: 1, total: 2 });
    assert.deepEqual(dsp.trueplay, { on: 1, total: 1 });
    assert.equal(dsp.players.find((p) => p.name === "Room 1").trueplay, null);
  },
);
