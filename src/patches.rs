use crate::patch::{MatchRule, Patch};

pub const JS_PATCHES: &[Patch] = &[
    // The bundle digest pins the full source. Use neighboring declarations as
    // boundaries instead of vendoring entire minified constructors here.
    Patch {
        id: "player_helpers_and_shortcuts",
        rationale: "install shared device, input and playback helpers at a declaration boundary",
        rule: MatchRule::Until("function ResizeManager()"),
        target: "function KeyManager(e)",
        replacement: concat!(
            include_str!("web/connection.js"),
            include_str!("web/sonos.js"),
            include_str!("web/mute.js"),
            include_str!("web/track.js"),
            include_str!("web/touch.js"),
            include_str!("web/keyboard.js"),
        ),
    },
    Patch {
        id: "prev_button_supports_skip",
        rationale: "skip tracks or seek back in episodes",
        rule: MatchRule::Until(",Orthoplay.Player.Source="),
        target: "Orthoplay.Player.Prev=function(t)",
        replacement: r#"Orthoplay.Player.Prev=trackButton("prev")"#,
    },
    Patch {
        id: "next_button_supports_skip",
        rationale: "skip tracks or seek forward in episodes",
        rule: MatchRule::Until(",Orthoplay.Player.Orthoremote="),
        target: "Orthoplay.Player.Next=function(t)",
        replacement: r#"Orthoplay.Player.Next=trackButton("next")"#,
    },
    // upstream privacy bar triggers a 50px black spacer row on fresh origins
    Patch {
        id: "bar_cookies_suppress_spacer",
        rationale: "replace dead te privacy cookie bar w/ empty hidden node",
        rule: MatchRule::Until(",Orthoplay.Lobby.BarUpgrade="),
        target: "Orthoplay.Lobby.BarCookies=function",
        replacement: r#"Orthoplay.Lobby.BarCookies=function ctor(){this.html=$.makebuilder(function(){return $.div(".hidden")})}"#,
    },
    Patch {
        id: "transport_head_drag_guard",
        rationale: "prevent track_seek(undefined) on non-seekable airplay drag",
        rule: MatchRule::ExactOnce,
        target: "this.headDragStart=function(t){this.canseek&&(this.interacting=!0,this.seek(t))},this.headDragMove=function(t){this.seek(t)},this.headDragEnd=function(){client.track_seek(this.seekTime),setTimeout(_.bind(function(){this.interacting=!1},this),250)}",
        replacement: r#"this.headDragStart=function(t){this.canseek&&(this.interacting=!0,this.seek(t))},this.headDragMove=function(t){this.canseek&&this.interacting&&this.seek(t)},this.headDragEnd=function(){this.canseek&&this.interacting&&("number"==typeof this.seekTime&&isFinite(this.seekTime)&&client.track_seek(this.seekTime),setTimeout(_.bind(function(){this.interacting=!1},this),250))}"#,
    },
    Patch {
        id: "transport_settitle_loop_guard",
        rationale: "bound svg title truncation loop on zero-width/cjk rects",
        rule: MatchRule::ExactOnce,
        target: r#"else for(;s.getRect().width>r;)t=t.substring(0,t.length-6),e(t+="...");"#,
        replacement: r#"else for(;r>20&&t.length>4&&s.getRect().width>r;)t=t.substring(0,t.length-6),e(t+="...");"#,
    },
    Patch {
        id: "transport_prev_next_guard",
        rationale: "gate bottom transport prev/next on canskip and share podcast seek",
        rule: MatchRule::ExactOnce,
        target: "this.controlPlay=function(){this.canplaystop&&(this.isPlaying?client.playback_stop():client.playback_start())},this.controlPrev=function(){client.track_skip_to_prev()},this.controlNext=function(){client.track_skip_to_next()}",
        replacement: "this.controlPlay=function(){this.canplaystop&&(this.isPlaying?client.playback_stop():client.playback_start())},this.controlPrev=function(){this.canskip&&(this.player&&this.player.prev?this.player.prev.click():client.track_skip_to_prev())},this.controlNext=function(){this.canskip&&(this.player&&this.player.next?this.player.next.click():client.track_skip_to_next())}",
    },
    Patch {
        id: "orthoremote_wheel_fixes",
        rationale: "frame-paced wheel input, OD-11 delta batching and Sonos controls",
        rule: MatchRule::Until(",Orthoplay.Player.Play="),
        target: "Orthoplay.Player.Orthoremote=function",
        replacement: concat!(
            "Orthoplay.Player.Orthoremote=",
            include_str!("web/remote.js")
        ),
    },
    // permanent element touch listeners avoid webkit scrolling-tree rebuild on every touchstart
    Patch {
        id: "ondrag_non_passive_ios_touch",
        rationale: "attach permanent explicit-passive touch listeners directly on elm for 120hz ios wheel tracking w/o scroll hijacking",
        rule: MatchRule::Until("}else{var e=function(t){return t.clientX"),
        target: r#"if("ontouchstart"in window){var l=function(t)"#,
        replacement: r#"if("ontouchstart"in window){bindTouchDrag(this.elm,i,s,n,o,r)"#,
    },
    // webkitTransitionEnd can miss on modern ios/reduced-motion, deadlocking showPlayer() w/ blockUI(true)
    Patch {
        id: "on_transition_end_fallback",
        rationale: "add 300ms fallback to _onTransitionEnd so showPlayer/showLobby never deadlock UI",
        rule: MatchRule::ExactOnce,
        target: r#"n._onTransitionEnd=function(e){var i=this.elm,s=null;s="onwebkittransitionend"in window?"webkitTransitionEnd":"transitionend",i.addEventListener(s,function(t){e(t),i.removeEventListener(s,arguments.callee)},!1)}"#,
        replacement: r#"n._onTransitionEnd=function(e){var i=this.elm,done=!1,tmo=null;function f(ev){done||(done=!0,clearTimeout(tmo),i.removeEventListener("transitionend",f,!1),e(ev))}i.addEventListener("transitionend",f,!1),tmo=setTimeout(f,300)}"#,
    },
    // prevent div.groups drag from swallowing vertical page scroll on ios
    Patch {
        id: "groups_allow_vertical_scroll_handlers",
        rationale: "lock div.groups drag to horizontal swipes when >1 group so vertical scroll works on ios",
        rule: MatchRule::ExactOnce,
        target: "Orthoplay.Player.Groups=function groups(i){function t(t){1<g.length&&(p.orgPointX=t.x,p.orgScrollLeft=C)}function e(t){1<g.length&&o(p.orgScrollLeft+p.orgPointX-t.x)}function s(){D()}",
        replacement: "Orthoplay.Player.Groups=function groups(i){function t(t){p._dragDir=0,1<g.length&&(p.orgPointX=t.x,p.orgPointY=t.y,p.orgScrollLeft=C)}function e(t){if(1<g.length){var dx=t.x-p.orgPointX,dy=t.y-p.orgPointY;0===p._dragDir&&(6<Math.abs(dx)||6<Math.abs(dy))&&(p._dragDir=Math.abs(dx)>Math.abs(dy)?1:-1),1===p._dragDir&&o(p.orgScrollLeft-dx)}}function s(){1===p._dragDir&&D(),p._dragDir=0}",
    },
    Patch {
        id: "groups_ondrag_passive_scroll",
        rationale: "do not call preventDefaultMove on div.groups so ios can scroll off speaker panel",
        rule: MatchRule::ExactOnce,
        target: "v.onDrag(this,t,e,s,{delay:0,preventDefaultMove:!0,stopPropagationMove:!0,stopPropagationStart:!0})",
        replacement: "v.onDrag(this,t,e,s,{delay:0,preventDefaultMove:!1,stopPropagationMove:!1,stopPropagationStart:!1})",
    },
    // mixed-content ws:// on https:// throws SecurityError synchronously
    Patch {
        id: "od11_socket_ws_try_catch",
        rationale: "catch synchronous WebSocket SecurityError so failed connect degrades cleanly",
        rule: MatchRule::ExactOnce,
        target: "this.od11=t,this._sock=new WebSocket(s),",
        replacement: "this.od11=t;try{this._sock=new WebSocket(s)}catch(_e){this._sock={readyState:3,bufferedAmount:0,close:function(){},send:function(){}}}this._sock&&(this._sock.readyState===3&&setTimeout(function(){a.od11.triggerEvent(\"disconnected\",a.od11)},0)),",
    },
    Patch {
        id: "socket_onmessage_ref_error",
        rationale: "fix ReferenceError on unknown ws frames (undefined state[i])",
        rule: MatchRule::ExactOnce,
        target: r#"n?n(e):(console.log("unknown message",state[i]),Raven.captureMessage("unknown socket message "+state[i].update))"#,
        replacement: r#"n?n(e):console.log("unknown message",e)"#,
    },
    Patch {
        id: "responder_handle_state_global_i",
        rationale: "fix implicit window.i leak in OD11.Responder._handle_state",
        rule: MatchRule::ExactOnce,
        target: r#"this._handle_state=function(t){for(i=0;i<t.length;i++){var e=h.od11.sock.response_proxy[t[i].update];e?e(t[i]):(console.log("unknown state update message",t[i]),Raven.captureMessage("unknown socket message "+t[i].update))}}"#,
        replacement: r#"this._handle_state=function(t){for(var i=0;i<t.length;i++){var e=h.od11.sock.response_proxy[t[i].update];e?e(t[i]):console.log("unknown state update message",t[i])}}"#,
    },
    Patch {
        id: "responder_client_color_null_guard",
        rationale: "guard client_color_changed against unknown sid",
        rule: MatchRule::ExactOnce,
        target: r#"this.client_color_changed=function(t,e){this.od11.sid===e&&$.dispatchEvent("setColor",t),$.dispatchEvent("client-color-changed",e,t),this.od11.clients[e].color_index=t}"#,
        replacement: r#"this.client_color_changed=function(t,e){this.od11.sid===e&&$.dispatchEvent("setColor",t),$.dispatchEvent("client-color-changed",e,t),this.od11.clients[e]&&(this.od11.clients[e].color_index=t)}"#,
    },
    Patch {
        id: "resize_manager_null_guard",
        rationale: "guard ResizeManager before #configurator mounts",
        rule: MatchRule::ExactOnce,
        target: r#"this._configurator||(this._configurator=document.getElementById("configurator")),this._configurator.style.paddingRight=640<t?Math.floor(.5*e)%5+"px":"0px""#,
        replacement: r#"this._configurator||(this._configurator=document.getElementById("configurator")),this._configurator&&(this._configurator.style.paddingRight=640<t?Math.floor(.5*e)%5+"px":"0px")"#,
    },
    Patch {
        id: "not_master_connection_manager_arg",
        rationale: "pass ConnectionManager to new OD11(t, this) on notMaster",
        rule: MatchRule::ExactOnce,
        target: r#"$.subscribeEvent("notMaster",_.bind(function(t){var e=this.getSpeakerByIp(t);e===undefined&&(e=new OD11(t)),this.connect(e)},t))"#,
        replacement: r#"$.subscribeEvent("notMaster",_.bind(function(t){var e=this.getSpeakerByIp(t);e===undefined&&(e=new OD11(t,this)),this.connect(e)},t))"#,
    },
    Patch {
        id: "odscanner_undefined_ip_guard",
        rationale: "guard ODScanner.scan against empty ip",
        rule: MatchRule::ExactOnce,
        target: r#"s.scan=function(t){console.log("scanning:",t);var e=this;this.ip=t,this.img.src="http://"+t+this.od.imagePath+"?ts="+(new Date).getTime(),this.timeout=setTimeout(function(){null!==e.timeout&&e.onerror()},4e3)}"#,
        replacement: r#"s.scan=function(t){if(!t)return this.od.afterFailedScan();console.log("scanning:",t);var e=this;this.ip=t,this.img.src="http://"+t+this.od.imagePath+"?ts="+(new Date).getTime(),this.timeout=setTimeout(function(){null!==e.timeout&&e.onerror()},4e3)}"#,
    },
    Patch {
        id: "add_dev_client_methods",
        rationale: "expose dev_get_status and dev_get_speaker_info rpcs",
        rule: MatchRule::ExactOnce,
        target: r#"n.track_skip_to_prev=function(){n.send("track_skip_to_prev",{})}}"#,
        replacement: r#"n.track_skip_to_prev=function(){n.send("track_skip_to_prev",{})},n.dev_get_status=function(){n.send("dev_get_status",{})},n.dev_get_speaker_info=function(){n.send("dev_get_speaker_info",{})}}"#,
    },
    Patch {
        id: "responder_dev_speaker_info",
        rationale: "capture svn_rev/primary/mode from dev_speaker_info",
        rule: MatchRule::ExactOnce,
        target: "this.dev_speaker_info=function(){},",
        replacement: r#"this.dev_speaker_info=function(t,e,i,s){this.od11.dev_svn_rev=s,this.od11.dev_primary=i,this.od11.dev_mode=e,$.dispatchEvent("dev-telemetry",this.od11)},"#,
    },
    Patch {
        id: "responder_dev_status",
        rationale: "capture bass/treble mute and mode from dev_status",
        rule: MatchRule::ExactOnce,
        target: "this.dev_status=function(){},",
        replacement: r#"this.dev_status=function(t,e,i,s){this.od11.dev_bass_mute=t,this.od11.dev_treble_mute=s,this.od11.dev_mode=i,$.dispatchEvent("dev-telemetry",this.od11)},"#,
    },
    Patch {
        id: "responder_group_joined_trigger_dev",
        rationale: "query dev telemetry upon group_joined",
        rule: MatchRule::ExactOnce,
        target: r#"this._handle_state(s),client.track_get_pos(),this.od11.triggerEvent("groupJoined",p)"#,
        replacement: r#"this._handle_state(s),client.track_get_pos(),client.dev_get_status&&client.dev_get_status(),client.dev_get_speaker_info&&client.dev_get_speaker_info(),this.od11.triggerEvent("groupJoined",p)"#,
    },
    Patch {
        id: "ws_speaker_state_preserve_wifi_sleep",
        rationale: "retain wifi_quality/sleep_enable and broadcast speaker-state for toolbar mute indicator",
        rule: MatchRule::ExactOnce,
        target: "e.revision=t.revision;e.num_friends!=t.num_friends&&!0,",
        replacement: r#"e.revision=t.revision,t.wifi_quality!==undefined&&(e.wifi_quality=t.wifi_quality),t.sleep_enable!==undefined&&(e.sleep_enable=t.sleep_enable),$.dispatchEvent("speaker-state",e);e.num_friends!=t.num_friends&&!0,"#,
    },
    Patch {
        id: "ws_speaker_added_emit_state",
        rationale: "emit speaker-state on initial speaker_added so toolbar mute indicator syncs at connect",
        rule: MatchRule::ExactOnce,
        target: r#"t.ws_speaker_added=function(t){if(this.speakers_by_mac[t.mac]===undefined){t.uuid&&(this.speakers_by_id[t.uuid]=t),this.speakers_by_mac[t.mac]=t;var e=this.groups[t.group_id];e?e.addSpeaker(t):(console.log("speaker has no group, skipping this speaker!"),Raven.captureMessage("WS: Missing group for speaker!",{tags:{web:"inconsistent_state"},extra:{speaker_uuid:t.uuid,group_id:t.group_id,ip:t.ip,mac:t.mac}}))}else this.ws_speaker_state_changed(t)}"#,
        replacement: r#"t.ws_speaker_added=function(t){if(this.speakers_by_mac[t.mac]===undefined){t.uuid&&(this.speakers_by_id[t.uuid]=t),this.speakers_by_mac[t.mac]=t;var e=this.groups[t.group_id];e?e.addSpeaker(t):console.log("speaker has no group, skipping this speaker!"),$.dispatchEvent("speaker-state",t)}else this.ws_speaker_state_changed(t)}"#,
    },
    // center svgs inside non-square tiles in full-width fit-height view
    Patch {
        id: "asset_unpack_svg_center_aspect",
        rationale: "use xMidYMid meet on unpacked svgs so icons and wheel stay centered in full-width fit-height tiles",
        rule: MatchRule::ExactOnce,
        target: "unpack_unique_svg:function(t,e){return this.add_svg_id(decodeURIComponent(this.svg[t]),e)},unpack_svg:function(t){return decodeURIComponent(this.svg[t])}",
        replacement: r#"unpack_unique_svg:function(t,e){return this.add_svg_id(decodeURIComponent(this.svg[t]).replace("xMinYMin","xMidYMid"),e)},unpack_svg:function(t){return decodeURIComponent(this.svg[t]).replace("xMinYMin","xMidYMid")}"#,
    },
    // bind widget refs on Player (upstream left them unbound), drop dead cloud modals, wire Media Session + tab title
    Patch {
        id: "player_native_bindings_and_media_session",
        rationale: "expose play/source/prev/next/color/eq on Player, drop dead cloud dialogs, wire navigator.mediaSession + document.title",
        rule: MatchRule::Until(",Orthoplay.Player.Color="),
        target: "Orthoplay.Player=function(e){this.root=e",
        replacement: concat!("Orthoplay.Player=", include_str!("web/player.js")),
    },
    // replicates top-left two squares on top right: left=red when muted, right=spotify green (src 1) or ko-ii orange (sonos sync); click toggles fit/full (shift-click or mobile toggles mute)
    Patch {
        id: "toolbar_status_squares_and_fit_view",
        rationale: "strip dead cloud/cookie/nowifi/user bars, wire web disconnect bar, optimistic group mute toggle & fit toggle",
        rule: MatchRule::Until(",Orthoplay.Player.Toolbar.Alert="),
        target: "Orthoplay.Player.Toolbar=function",
        replacement: concat!("Orthoplay.Player.Toolbar=", include_str!("web/toolbar.js")),
    },
    // upstream hid Disconnected bar in web mode and never hid it on reconnect
    Patch {
        id: "toolbar_disconnected_web_retry",
        rationale: "show speaker ip & 1-click retry in Disconnected bar on web disconnect and hide on speakerConnected",
        rule: MatchRule::Until(",Orthoplay.Player.Toolbar.NoWifi="),
        target: "Orthoplay.Player.Toolbar.Disconnected=function",
        replacement: concat!(
            "Orthoplay.Player.Toolbar.Disconnected=",
            include_str!("web/disconnected.js")
        ),
    },
    Patch {
        id: "configurator_drop_dead_claim_button",
        rationale: "drop dead TE cloud claim button from speaker configurator",
        rule: MatchRule::ExactOnce,
        target: "window.orthoplay.is_standalone||t.push(this._claimSpeaker=new Orthoplay.Player.Groups.Configurator.ClaimSpeaker(this)),",
        replacement: "",
    },
    Patch {
        id: "configurator_toggle_extras_refresh_sonos",
        rationale: "refresh sonos loudness/trueplay state whenever extra speaker info drawer expands",
        rule: MatchRule::ExactOnce,
        target: r#"$(this._extras).applyClass("hidden",!1),setTimeout"#,
        replacement: r#"$(this._extras).applyClass("hidden",!1),this._info.refreshSonos(),setTimeout"#,
    },
    Patch {
        id: "configurator_mute_uses_fade",
        rationale: "route single-speaker Configurator.Mute through smooth toolbar mute fade & sonos sync",
        rule: MatchRule::ExactOnce,
        target: "var e=this.configurator.speaker.mac,i=this.configurator.speaker.muted;client.speaker_set_mute_state(e,!i)",
        replacement: "const { group, speaker } = this.configurator;
            if (Object.keys(group?.speakers ?? {}).length <= 1) orthoplay.player.toolbar.toggleMute();
            else client.speaker_set_mute_state(speaker.mac, !speaker.muted)",
    },
    Patch {
        id: "configurator_info_native_hw_rows",
        rationale: "add wifi quality, auto sleep, max volume, standby, svn_rev, and KO-II orange sonos loudness/trueplay rows to Configurator.Info",
        rule: MatchRule::Until(",Orthoplay.Player.Groups.Configurator.Remotes="),
        target: "Orthoplay.Player.Groups.Configurator.Info=function",
        replacement: concat!(
            "Orthoplay.Player.Groups.Configurator.Info=",
            include_str!("web/info.js")
        ),
    },
    Patch {
        id: "strip_fast_fonts_tracker",
        rationale: "strip fast.fonts.net tracker",
        rule: MatchRule::ExactOnce,
        target: r#"!function(){var t=document.createElement("script");t.type="text/javascript",t.async="true",t.src=("https:"==document.location.protocol?"https:":"http:")+"//fast.fonts.net/t/trackingCode.js",(document.getElementsByTagName("head")[0]||document.getElementsByTagName("body")[0]).appendChild(t)}(),"#,
        replacement: "",
    },
    Patch {
        id: "strip_dead_server_cloud_calls",
        rationale: "neutralize dead orthoplay.com/online.js, /login.json, /logout.json, /check.js cloud calls",
        rule: MatchRule::Until(",create_user:function"),
        target: "checkOnline:function(e){var t=(new Date).getTime()",
        replacement: "checkOnline:function(e){e&&e(!1)},isLoggedIn:function(){return!1},login:function(t,e,i,s){s&&s(\"offline\")},logout:function(){},checkLocation:function(){},phoneGapRefreshSpeakerList:function(i){i&&i(!1)}",
    },
    Patch {
        id: "disable_dead_cloud_claim",
        rationale: "skip dead TE cloud speaker claim on connect",
        rule: MatchRule::ExactOnce,
        target: r#"ConnectionManager.Claim=function(i){var e=[];this.add=function(t){console.log("adding Should Setup for ",t),t&&e.push(t)},this.perform=function(){_.each(e,function(t){var e=i.speakers_by_id[t];e&&!e.configured&&(console.log("Claiming speaker",e),e.claim())}),e=[]}}"#,
        replacement: "ConnectionManager.Claim=function(){this.add=function(){},this.perform=function(){}}",
    },
    Patch {
        id: "persist_speaker_ip_localstorage",
        rationale: "persist last speaker ip in localStorage",
        rule: MatchRule::ExactOnce,
        target: r#"Cookie.setValue("last_ip_"+window.remote_ip,t.ip),"#,
        replacement: r#"Cookie.setValue("last_ip_"+window.remote_ip,t.ip),orthoplay_ls("orthoplay_last_ip",t.ip),"#,
    },
    Patch {
        id: "scan_seed_localstorage_ip",
        rationale: "seed ODScanner w/ localStorage ip before mDNS fallback",
        rule: MatchRule::ExactOnce,
        target: r#"var i=Cookie.getValue("last_ip_"+window.remote_ip);i!==undefined&&e.addPotentialSpeaker(i),"#,
        replacement: r#"var li=orthoplay_ls("orthoplay_last_ip");li&&e.addPotentialSpeaker(li);var i=Cookie.getValue("last_ip_"+window.remote_ip);i!==undefined&&e.addPotentialSpeaker(i),"#,
    },
    Patch {
        id: "tool_menu_connect_by_ip",
        rationale: "add connect by ip and sonos bridge items to info menu",
        rule: MatchRule::ExactOnce,
        target: r#"this._gd=$.div(".row.choice.link","\xa0\xa0\xa0user guides\xa0\xa0\xa0\xa0"),this._te=$.div(".row.choice.link","\xa0\xa0\xa0teenage engineering\xa0\xa0\xa0\xa0")));return(this.wrapper=t).onclick=function(t){t.stopPropagation(),i.display(!1),i.dismissCb()},this._gd.onclick=function(t){t.stopPropagation(),i.display(!1),i.dismissCb(),window.open("https://teenageengineering.com/guides/od-11","_blank")},"#,
        replacement: r#"this._ipbtn=$.div(".row.choice.link","\xa0\xa0\xa0connect by ip\xa0\xa0\xa0\xa0"),this._sonosbtn=$.div(".row.choice.link","\xa0\xa0\xa0sonos bridge\xa0\xa0\xa0\xa0"),this._gd=$.div(".row.choice.link","\xa0\xa0\xa0user guides\xa0\xa0\xa0\xa0"),this._te=$.div(".row.choice.link","\xa0\xa0\xa0teenage engineering\xa0\xa0\xa0\xa0")));return(this.wrapper=t).onclick=function(t){t.stopPropagation(),i.display(!1),i.dismissCb()},this._ipbtn.onclick=function(t){t.stopPropagation(),i.display(!1),i.dismissCb(),orthoplay_connectIp()},this._sonosbtn.onclick=function(t){t.stopPropagation(),i.display(!1),i.dismissCb(),orthoplay_sonos.configure()},this._gd.onclick=function(t){t.stopPropagation(),i.display(!1),i.dismissCb(),window.open("https://teenageengineering.com/guides/od-11","_blank")},"#,
    },
    // stops dead te-id forms/password inputs from mounting in lobby dom
    Patch {
        id: "lobby_drop_dead_teid_screens",
        rationale: "skip mounting 8 dead TE-ID auth screens in Lobby",
        rule: MatchRule::ExactOnce,
        target: "this.screens.push(this.login=new Orthoplay.Lobby.Login(this)),this.screens.push(this.create_te_id=new Orthoplay.Lobby.CreateTeId(this)),this.screens.push(this.create_te_id_sent=new Orthoplay.Lobby.CreateTeIdSent(this)),this.screens.push(this.confirm_te_id=new Orthoplay.Lobby.ConfirmTeId(this)),this.screens.push(this.forgotten_pw=new Orthoplay.Lobby.ForgottenPw(this)),this.screens.push(this.forgotten_pw_sent=new Orthoplay.Lobby.ForgottenPwSent(this)),this.screens.push(this.recover_pw=new Orthoplay.Lobby.RecoverPw(this)),this.screens.push(this.te_id_created=new Orthoplay.Lobby.TeIdCreated(this)),",
        replacement: "",
    },
    Patch {
        id: "lobby_subcontent_drop_dead_eula",
        rationale: "skip mounting dead EULA text block in Lobby.Subcontent",
        rule: MatchRule::ExactOnce,
        target: "this.screens.push(this.eula=new Orthoplay.Lobby.Subcontent.Eula(this)),",
        replacement: "",
    },
    // Subcontent.lastPrio stays pinned high until explicitly reset w/ {prio:10,resetprio:0}
    Patch {
        id: "lobby_fix_https_cookie_and_pop",
        rationale: "drop orthoplay.com/check.js ping; make Lobby.pop stop setup, reset subcontent, reconnect",
        rule: MatchRule::ExactOnce,
        target: r#"this.fix_https_cookie=function(){-1===document.cookie.indexOf("orthoplay_session")&&((new Image).src="https://www.orthoplay.com/check.js")},this.show=function(){this.reconnect_if_needed(),this.fix_https_cookie(),$(this.__node__).removeClass("hidden")},this.hide=function(){$(this.__node__).addClass("hidden")},this.showScreen=function(t,e){this.currentScreen=t;for(var i=0;i<this.screens.length;i++)this.screens[i].setVisible(this.screens[i]===t,e)},this.pop=function(){this.state!==this.STATE_SETUP_FLOW&&Server.isLoggedIn(),this.showScreen(this.first)},"#,
        replacement: r#"this.fix_https_cookie=function(){},this.show=function(){this.reconnect_if_needed(),$(this.__node__).removeClass("hidden")},this.hide=function(){$(this.__node__).addClass("hidden")},this.showScreen=function(t,e){this.currentScreen=t;for(var i=0;i<this.screens.length;i++)this.screens[i].setVisible(this.screens[i]===t,e)},this.pop=function(){this.setup&&this.setup.stopLookingForSpeaker(),this.showScreen(this.first),$.dispatchEvent("lobby-showdefaultsubcontent",null,{prio:10,resetprio:0}),this.reconnect_if_needed()},"#,
    },
    Patch {
        id: "lobby_install_connect_back_link",
        rationale: "add back link to InstallConnect",
        rule: MatchRule::ExactOnce,
        target: r#"this._templink=$.p(".inactive",Asset.unpack_svg_in_wrap("svg-inline","lobby_c2")," ",t("lobby.install_connect.text2")))})"#,
        replacement: r#"this._templink=$.p(".inactive",Asset.unpack_svg_in_wrap("svg-inline","lobby_c2")," ",t("lobby.install_connect.text2")),$.br(),this._back=$.p(".link","\u2190 back"));return this._back.onclick=function(ev){ev.stopPropagation(),e.pop()},el})"#,
    },
    Patch {
        id: "lobby_install_connect_bind_el",
        rationale: "bind InstallConnect root div for back handler",
        rule: MatchRule::ExactOnce,
        target: r#"Orthoplay.Lobby.InstallConnect=function(e){this.lobby=e,this.lobby.setup.bindEvent("found-speaker",this,function(){e.showScreen(e.install_wifi)}),this.html=$.makebuilder(function(){return $.div(".inline",$.br(),$.br(),$.p(t("lobby.first.install")),$.br(),$.p(Asset.unpack_svg_in_wrap("svg-inline","lobby_c1")," ",t("lobby.install_connect.text1")),"#,
        replacement: r#"Orthoplay.Lobby.InstallConnect=function(e){this.lobby=e,this.lobby.setup.bindEvent("found-speaker",this,function(){e.showScreen(e.install_wifi)}),this.html=$.makebuilder(function(){var el=$.div(".inline",$.br(),$.br(),$.p(t("lobby.first.install")),$.br(),$.p(Asset.unpack_svg_in_wrap("svg-inline","lobby_c1")," ",t("lobby.install_connect.text1")),"#,
    },
    Patch {
        id: "lobby_install_wac_mac_back_link",
        rationale: "add back link to InstallWacMac",
        rule: MatchRule::ExactOnce,
        target: r#"Orthoplay.Lobby.InstallWacMac=function(e){this.lobby=e,this.html=$.makebuilder(function(){return $.div(".inline",$.br(),$.br(),$.p(t("lobby.first.install")),$.br(),$.p(Asset.unpack_svg_in_wrap("svg-inline","lobby_c1")," ",t("lobby.install_wac_mac.text1")),$.p(Asset.unpack_svg_in_wrap("svg-inline","lobby_c2")," ",t("lobby.install_wac_mac.text2")))})"#,
        replacement: r#"Orthoplay.Lobby.InstallWacMac=function(e){this.lobby=e,this.html=$.makebuilder(function(){var el=$.div(".inline",$.br(),$.br(),$.p(t("lobby.first.install")),$.br(),$.p(Asset.unpack_svg_in_wrap("svg-inline","lobby_c1")," ",t("lobby.install_wac_mac.text1")),$.p(Asset.unpack_svg_in_wrap("svg-inline","lobby_c2")," ",t("lobby.install_wac_mac.text2")),$.br(),this._back=$.p(".link","\u2190 back"));return this._back.onclick=function(ev){ev.stopPropagation(),e.pop()},el})"#,
    },
    Patch {
        id: "lobby_install_wac_ios_back_link",
        rationale: "add back link to InstallWacIos",
        rule: MatchRule::ExactOnce,
        target: r#"Orthoplay.Lobby.InstallWacIos=function(e){this.lobby=e,this.html=$.makebuilder(function(){return $.div(".inline",$.br(),$.br(),$.p(t("lobby.first.install")),$.br(),$.p(Asset.unpack_svg_in_wrap("svg-inline","lobby_c1")," ",t("lobby.install_wac_ios.text1")),$.p(Asset.unpack_svg_in_wrap("svg-inline","lobby_c2")," ",t("lobby.install_wac_ios.text2")),$.p(Asset.unpack_svg_in_wrap("svg-inline","lobby_c3")," ",t("lobby.install_wac_ios.text3")))})"#,
        replacement: r#"Orthoplay.Lobby.InstallWacIos=function(e){this.lobby=e,this.html=$.makebuilder(function(){var el=$.div(".inline",$.br(),$.br(),$.p(t("lobby.first.install")),$.br(),$.p(Asset.unpack_svg_in_wrap("svg-inline","lobby_c1")," ",t("lobby.install_wac_ios.text1")),$.p(Asset.unpack_svg_in_wrap("svg-inline","lobby_c2")," ",t("lobby.install_wac_ios.text2")),$.p(Asset.unpack_svg_in_wrap("svg-inline","lobby_c3")," ",t("lobby.install_wac_ios.text3")),$.br(),this._back=$.p(".link","\u2190 back"));return this._back.onclick=function(ev){ev.stopPropagation(),e.pop()},el})"#,
    },
    Patch {
        id: "lobby_install_wifi_back_link",
        rationale: "add back link to InstallWifi",
        rule: MatchRule::ExactOnce,
        target: r#"this.messages=new Orthoplay.Lobby.Messages);$(this._check).addClass("checkmark")"#,
        replacement: r#"this.messages=new Orthoplay.Lobby.Messages,$.br(),this._back=$.p(".link","\u2190 back"));this._back.onclick=function(ev){ev.stopPropagation(),n.pop()};$(this._check).addClass("checkmark")"#,
    },
    Patch {
        id: "lobby_install_success_back_link",
        rationale: "add back link to InstallSuccess",
        rule: MatchRule::ExactOnce,
        target: r#"Orthoplay.Lobby.InstallSuccess=function(e){this.lobby=e,this.html=$.makebuilder(function(){return $.div(".inline",$.br(),$.br(),$.p(t("lobby.install_success.text1")),$.p(t("lobby.install_success.text2")," ",this._ssid=$.span()),$.br())})"#,
        replacement: r#"Orthoplay.Lobby.InstallSuccess=function(e){this.lobby=e,this.html=$.makebuilder(function(){var el=$.div(".inline",$.br(),$.br(),$.p(t("lobby.install_success.text1")),$.p(t("lobby.install_success.text2")," ",this._ssid=$.span()),$.br(),this._back=$.p(".link","\u2190 back"));return this._back.onclick=function(ev){ev.stopPropagation(),e.pop()},el})"#,
    },
    // upstream forgot && t on found_fast and let the 600ms scanning timer clobber SpeakerFound on 500-600ms scans
    Patch {
        id: "lobby_speaker_discovery_found_fast_guard",
        rationale: "require speaker found for found_fast, guard 600ms scanning timer race, trim slow-scan lag, sync SpeakerFound on connect by ip",
        rule: MatchRule::Until("},Orthoplay.Lobby.buildSetVisible="),
        target: r#"this.orthoplay.connection_manager.bindEvent("speakerDiscoveryStart""#,
        replacement: "bindDiscovery(this,n)",
    },
    // window.orthoplay is still undefined during Lobby ctor and upstream hid SpeakerFound even on connect
    Patch {
        id: "lobby_speaker_found_bind_cm",
        rationale: "bind SpeakerFound to e.lobby.orthoplay.connection_manager and only hide on disconnect",
        rule: MatchRule::ExactOnce,
        target: r#"this.setCurrentGroup=function(t){$(this._name).setText(t?t.groupName():""),$(this.__node__).hasClass("current")&&$.dispatchEvent("lobby-showdefaultsubcontent",Orthoplay.Lobby.Subcontent.NoSpeakerFound)},window.orthoplay&&(orthoplay.connection_manager.bindEvent("speakerConnected",this,this.setCurrentGroup),orthoplay.connection_manager.bindEvent("speakerDisconnected",this,this.setCurrentGroup)),"#,
        replacement: r#"this.setCurrentGroup=function(t){var o=e&&e.lobby&&e.lobby.orthoplay,ok=!!(t&&o&&o.connection_manager&&o.connection_manager.isConnected());$(this._name).setText(ok?(t.groupName()||"OD-11"):"OD-11"),!ok&&$(this.__node__).hasClass("current")&&$.dispatchEvent("lobby-showdefaultsubcontent",Orthoplay.Lobby.Subcontent.NoSpeakerFound)},e&&e.lobby&&e.lobby.orthoplay&&(e.lobby.orthoplay.connection_manager.bindEvent("speakerConnected",this,this.setCurrentGroup),e.lobby.orthoplay.connection_manager.bindEvent("speakerDisconnected",this,function(){this.setCurrentGroup(null)})),"#,
    },
    Patch {
        id: "lobby_no_speaker_https_hint",
        rationale: "show clickable http link in NoSpeakerFound if ever loaded over https",
        rule: MatchRule::ExactOnce,
        target: r#"Orthoplay.Lobby.Subcontent.NoSpeakerFound=function(t){this.subcontent=t,this.subimage="iosapp",this.html=$.makebuilder(function(){return $.div(".inline.portrait-hidden",$.p(".hang"),$.p(".nowrap"," "),$.br())}),this.setVisible=Orthoplay.Lobby.Subcontent.buildSetVisible()}"#,
        replacement: r#"Orthoplay.Lobby.Subcontent.NoSpeakerFound=function(t){var hs="https:"===window.location.protocol;this.subcontent=t,this.subimage=hs?null:"iosapp",this.html=$.makebuilder(function(){return hs?$.div(".inline",$.p(".hang"),$.p(".nowrap",$.a({"class":"link",href:"http://"+window.location.host+window.location.pathname+window.location.search},"open over http")),$.br()):$.div(".inline.portrait-hidden",$.p(".hang"),$.p(".nowrap"," "),$.br())}),this.setVisible=Orthoplay.Lobby.Subcontent.buildSetVisible()}"#,
    },
    Patch {
        id: "lobby_cube_image_clickable",
        rationale: "make od-11 cube image in lobby clickable to enter player when connected",
        rule: MatchRule::ExactOnce,
        target: "return this._nav.onclick=function(t){t.stopPropagation(),e.pop()},this._heading.onclick=function(t){t.stopPropagation(),e.setup.stopLookingForSpeaker(),e.showScreen(e.first),e.reconnect_if_needed()},t}",
        replacement: "return this._nav.onclick=function(t){t.stopPropagation(),e.pop()},this._heading.onclick=function(t){t.stopPropagation(),e.setup.stopLookingForSpeaker(),e.showScreen(e.first),e.reconnect_if_needed()},this._subContentImages&&this._subContentImages.__node__&&(this._subContentImages.__node__.onclick=function(t){n.connection_manager&&n.connection_manager.isConnected()&&(t.stopPropagation(),n.showPlayer())}),t}",
    },
    // strip dead te-id login/logout form & iframe; keep connect by ip, install, guides, scan
    Patch {
        id: "lobby_first_strip_cloud_add_connect_ip",
        rationale: "remove dead TE login/logout form/iframe from Lobby.First and wire connect by ip",
        rule: MatchRule::Until(",Orthoplay.Lobby.First.Login="),
        target: "Orthoplay.Lobby.First=function",
        replacement: concat!("Orthoplay.Lobby.First=", include_str!("web/lobby.js")),
    },
    Patch {
        id: "boot_url_search_params_ip",
        rationale: "strip dead ios app banner, parse ?ip= & ?sonos= params, wire sonos sync helper, reconnect on pwa resume",
        rule: MatchRule::Until("orthoplay.initialize()"),
        target: "window.orthoplay=new Orthoplay,isIOS()&&addSmartAppBanner()",
        replacement: "window.orthoplay = new Orthoplay(); $(t).prependChild(orthoplay); bootConnection();",
    },
];

pub const CSS_PATCHES: &[Patch] = &[
    // full-width fit-height deck (5/6) + transport (1/6 + 2px overscan so #ccc groups never peek 1px at bottom)
    Patch {
        id: "css_toolbar_status_squares_and_fit_view",
        rationale: "style top-right mute/spotify squares, full-width fit-height layout, ios wheel touch-action, pwa safe areas",
        rule: MatchRule::ExactOnce,
        target: "div.orthoheader div.orthobar .tool-link .tool-icon svg #rect1,div.orthoheader div.orthobar .tool-link .tool-icon svg #rect2{fill:#7f7f7f}",
        replacement: include_str!("web/player.css"),
    },
    // touch-action:none on div.groups blocked vertical scroll off speaker section on ios
    Patch {
        id: "css_groups_touch_action_pan_y",
        rationale: "change div.groups touch-action from none to pan-y so ios scrolls vertically off speaker section",
        rule: MatchRule::ExactOnce,
        target: "div.groups{position:relative;overflow:hidden;margin:0;padding:0;background:#cccccc;clear:both;touch-action:none}",
        replacement: "div.groups{position:relative;overflow:hidden;margin:0;padding:0;background:#cccccc;clear:both;touch-action:pan-y}",
    },
    // hidpi subpixel rounding lets 1px of #fff/#ff0 deck bleed above fixed top:0 header
    Patch {
        id: "css_fix_orthoheader_1px_bleed",
        rationale: "overscan fixed .orthoheader 2px w/ #1a1a1a bg + ios safe-area-inset-top",
        rule: MatchRule::ExactOnce,
        target: "div.orthoheader{position:fixed;z-index:9999;width:100%;top:0;left:0}",
        replacement: "div.orthoheader{position:fixed;z-index:9999;width:100%;top:-2px;left:0;padding-top:calc(env(safe-area-inset-top, 0px) + 2px);background-color:#1a1a1a}",
    },
    Patch {
        id: "css_fix_intrinsic_max_content",
        rationale: "replace dead width:intrinsic w/ width:max-content (fixes full-width .toolmenu)",
        rule: MatchRule::ExactCount(4),
        target: "width:-moz-max-content;width:intrinsic",
        replacement: "width:max-content",
    },
    Patch {
        id: "css_fix_typo_instrinsic_max_content",
        rationale: "fix upstream width:instrinsic typo on footer sides",
        rule: MatchRule::ExactCount(2),
        target: "width:-moz-max-content;width:instrinsic",
        replacement: "width:max-content",
    },
    Patch {
        id: "css_drop_redundant_intrinsic_fit_content",
        rationale: "drop dead width:intrinsic before width:fit-content",
        rule: MatchRule::ExactCount(2),
        target: "width:intrinsic;width:fit-content",
        replacement: "width:fit-content",
    },
];

// replaces dynamic per-visitor sentry/remote_ip script block so dist/index.html is deterministic
pub const HTML_BOOT_SCRIPT: &str = r#"<script>
  window.Raven = {
    config: function() { return { install: function() {} }; },
    setTagsContext: function() {},
    setExtraContext: function() {},
    captureMessage: function() {},
    captureException: function() {}
  };
  window.boot_root          = true;
  window.environment        = "prod";
  window.te_id              = null;
  window.speakers_list      = (function() {
    var list = [];
    try {
      var saved = localStorage.getItem("orthoplay_last_ip");
      if (saved) list.push(saved);
    } catch (_e) {}
    return list;
  })();
  window.speakers_revision_list = [];
  window.authenticity_token = null;
  window.remote_ip          = "lan";
  window.heroku_rev         = "nyoom-patched";
</script>"#;

pub const WEB_MANIFEST: &str = r##"{
  "name": "orthoplay",
  "short_name": "orthoplay",
  "start_url": "/",
  "display": "standalone",
  "background_color": "#1a1a1a",
  "theme_color": "#1a1a1a",
  "icons": [
    {
      "src": "/assets/favicon/AppIcon144x144-ec9aec2e9b9d5c6c3187e38f06ae873f2c15364b69bc21febca562b78d3aafbf.png",
      "sizes": "144x144",
      "type": "image/png"
    }
  ]
}
"##;
