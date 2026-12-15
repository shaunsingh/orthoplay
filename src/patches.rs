use crate::patch::{MatchRule, Patch};

pub const JS_PATCHES: &[Patch] = &[
    // upstream gated prev/next on supports_seek (false under airplay), keep supports_seek only for podcast +-15s
    Patch {
        id: "prev_button_supports_skip",
        rationale: "gate big prev tile on supports_skip (supports_seek only for spotify:episode)",
        rule: MatchRule::ExactOnce,
        target: r#"Orthoplay.Player.Prev=function(t){this.player=t;var e=this;this.html=$.makebuilder(function(){var t=$.div(".button.line-br.prev.clickable",this._svg=$.div(".svgwrap"));this._svg.innerHTML=Asset.unpack_svg("prev");var e=svgUtils(this._svg);return this._btn=$(e.find("btn").elm),this._seek=$(e.find("seek").elm),this.setModeSeek(!1),t.onclick=_.bind(this.click,this),t}),this.setModeSeek=function(t){this.isSeek=t,this._btn.applyClass("hidden",t),this._seek.applyClass("hidden",!t)},this.click=function(){var t=$(this.__node__);if(t.hasClass("clickable"))if(t.addClass("clicked"),setTimeout(function(){t.removeClass("clicked")},100),this.isSeek){var e=(this._position*this._duration_ms-15e3)/this._duration_ms;e=(e=1<e?1:e)<0?0:e,client.track_seek(e)}else client.track_skip_to_prev()},this.sourceChanged=_.bind(function(t,e){$(this.__node__).applyClass("clickable",t.supports_seek),$(this.__node__).applyClass("inactive",!t.supports_seek),e&&($(this.__node__).applyClass("inactive",!0),$(this.__node__).applyClass("clickable",!1))},this),$.subscribeEvent("source-changed",this.sourceChanged),$.subscribeEvent("switchTrack",function(t){e.setModeSeek(t&&t.url&&t.url&&t.url.startsWith("spotify:episode")),t&&(e._duration_ms=t.duration_ms)}),"#,
        replacement: r#"Orthoplay.Player.Prev=function(t){this.player=t;this._position=0;this._duration_ms=0;this._source=null;this._restricted=!1;var e=this;this.html=$.makebuilder(function(){var t=$.div(".button.line-br.prev.clickable",this._svg=$.div(".svgwrap"));this._svg.innerHTML=Asset.unpack_svg("prev");var e=svgUtils(this._svg);return this._btn=$(e.find("btn").elm),this._seek=$(e.find("seek").elm),this.setModeSeek(!1),t.onclick=_.bind(this.click,this),t}),this.updateAvailability=function(){if(!this.__node__||!this._source)return;var ok=!this._restricted&&(this.isSeek?!!this._source.supports_seek:!!this._source.supports_skip);$(this.__node__).applyClass("clickable",ok);$(this.__node__).applyClass("inactive",!ok)},this.setModeSeek=function(t){this.isSeek=!!(t&&(!this._source||this._source.supports_seek)),this._btn.applyClass("hidden",this.isSeek),this._seek.applyClass("hidden",!this.isSeek),this.updateAvailability()},this.click=function(){var t=$(this.__node__);if(t.hasClass("clickable"))if(t.addClass("clicked"),setTimeout(function(){t.removeClass("clicked")},100),this.isSeek&&this._duration_ms>0){var e=((this._position||0)*this._duration_ms-15e3)/this._duration_ms;e=(e=1<e?1:e)<0?0:e,client.track_seek(e)}else client.track_skip_to_prev()},this.sourceChanged=_.bind(function(t,e){this._source=t,this._restricted=!!e,this.setModeSeek(this.isSeek&&!!t.supports_seek),this.updateAvailability()},this),$.subscribeEvent("source-changed",this.sourceChanged),$.subscribeEvent("switchTrack",function(t){e.setModeSeek(!!(t&&t.url&&t.url.startsWith("spotify:episode"))),t&&(e._duration_ms=t.duration_ms||0)}),"#,
    },
    Patch {
        id: "next_button_supports_skip",
        rationale: "gate big next tile on supports_skip (supports_seek only for spotify:episode)",
        rule: MatchRule::ExactOnce,
        target: r#"Orthoplay.Player.Next=function(t){this.player=t;var e=this;this.html=$.makebuilder(function(){var t=$.div(".button.line-b.next.clickable",this._svg=$.div(".svgwrap"));this._svg.innerHTML=Asset.unpack_svg("next");var e=svgUtils(this._svg);return this._btn=$(e.find("btn").elm),this._seek=$(e.find("seek").elm),this.setModeSeek(!1),t.onclick=_.bind(this.click,this),t}),this.setModeSeek=function(t){this.isSeek=t,this._btn.applyClass("hidden",t),this._seek.applyClass("hidden",!t)},this.click=function(){var t=$(this.__node__);if(t.hasClass("clickable"))if(t.addClass("clicked"),setTimeout(function(){t.removeClass("clicked")},100),this.isSeek){var e=(this._position*this._duration_ms+15e3)/this._duration_ms;e=(e=1<e?1:e)<0?0:e,client.track_seek(e)}else client.track_skip_to_next()},this.sourceChanged=_.bind(function(t,e){$(this.__node__).applyClass("clickable",t.supports_seek),$(this.__node__).applyClass("inactive",!t.supports_seek),e&&($(this.__node__).applyClass("inactive",!0),$(this.__node__).applyClass("clickable",!1))},this),$.subscribeEvent("source-changed",this.sourceChanged),$.subscribeEvent("switchTrack",function(t){e.setModeSeek(t&&t.url&&t.url&&t.url.startsWith("spotify:episode")),t&&(e._duration_ms=t.duration_ms)}),"#,
        replacement: r#"Orthoplay.Player.Next=function(t){this.player=t;this._position=0;this._duration_ms=0;this._source=null;this._restricted=!1;var e=this;this.html=$.makebuilder(function(){var t=$.div(".button.line-b.next.clickable",this._svg=$.div(".svgwrap"));this._svg.innerHTML=Asset.unpack_svg("next");var e=svgUtils(this._svg);return this._btn=$(e.find("btn").elm),this._seek=$(e.find("seek").elm),this.setModeSeek(!1),t.onclick=_.bind(this.click,this),t}),this.updateAvailability=function(){if(!this.__node__||!this._source)return;var ok=!this._restricted&&(this.isSeek?!!this._source.supports_seek:!!this._source.supports_skip);$(this.__node__).applyClass("clickable",ok);$(this.__node__).applyClass("inactive",!ok)},this.setModeSeek=function(t){this.isSeek=!!(t&&(!this._source||this._source.supports_seek)),this._btn.applyClass("hidden",this.isSeek),this._seek.applyClass("hidden",!this.isSeek),this.updateAvailability()},this.click=function(){var t=$(this.__node__);if(t.hasClass("clickable"))if(t.addClass("clicked"),setTimeout(function(){t.removeClass("clicked")},100),this.isSeek&&this._duration_ms>0){var e=((this._position||0)*this._duration_ms+15e3)/this._duration_ms;e=(e=1<e?1:e)<0?0:e,client.track_seek(e)}else client.track_skip_to_next()},this.sourceChanged=_.bind(function(t,e){this._source=t,this._restricted=!!e,this.setModeSeek(this.isSeek&&!!t.supports_seek),this.updateAvailability()},this),$.subscribeEvent("source-changed",this.sourceChanged),$.subscribeEvent("switchTrack",function(t){e.setModeSeek(!!(t&&t.url&&t.url.startsWith("spotify:episode"))),t&&(e._duration_ms=t.duration_ms||0)}),"#,
    },
    // upstream privacy bar triggers a 50px black spacer row on fresh origins
    Patch {
        id: "bar_cookies_suppress_spacer",
        rationale: "replace dead te privacy cookie bar w/ empty hidden node",
        rule: MatchRule::ExactOnce,
        target: r#"Orthoplay.Lobby.BarCookies=function ctor(n){var o,r,a;this.html=$.makebuilder(function(){function e(t){o.show(t),a.show(t)}var i=Cookie.getValue("dismissed-privacy",!1);(orthoplay.is_standalone||orthoplay.is_phonegap)&&(i=!0),i||setTimeout(function(){$.dispatchEvent("show-cookie-bar",!0)},0);var s=n?"":".orthoheader";return o=$($.div(s,a=$($.div(".row.orthobar.cookies"+(i?".hidden":""),$.div(".heading.cloudtitle.clickable.nb",$.span(t("player.toolbar.orthoplay_uses")," "),$.a({"class":"barlink",href:"http://teenage.engineering/privacy-policy",target:"_blank"},t("player.toolbar.cookies")),$.span(t("player.toolbar.cookies_endtext"))),r=$.div(".user.clickable",Asset.unpack_svg_in_wrap(".led","cross"),$.div(".reveal","hide")))))),r.onclick=function(t){t.stopPropagation(),e(!1),Cookie.setValue("dismissed-privacy",!0),$.dispatchEvent("show-cookie-bar",!1)},$.subscribeEvent("show-cookie-bar",e),o.elm})}"#,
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
    // leading+trailing 16ms volume dispatch, cached drag rect, rAF view sync, vol-number tap for single-flight absolute sonos sync + smooth mute fade
    Patch {
        id: "orthoremote_wheel_fixes",
        rationale: "120hz rAF/cached-rect ios wheel, 16ms flush-on-end rpc, external dot sync, single-flight sonos sync/dsp & smooth od-11 mute fade",
        rule: MatchRule::ExactOnce,
        target: r#"Orthoplay.Player.Orthoremote=function(t){this.player=t,this.unit=320,this.radius=140,this.outer_radius=152.5,this.dot=15,this.offset={x:0,y:0},this.rotation=-135,this.volume=0,this.incoming_volume=null;var i=this,n=null;this.html=$.makebuilder(function(){var t=$.div(".player-volume.line-br_b",this._svg=$.div(".svgwrap"));return this.wrapper=$(t),this._svg.innerHTML=Asset.unpack_svg("orthoremote"),this.svg=svgUtils(this._svg),this._outer=this.svg.find("wheel"),this._inner=this.svg.find("indicator"),this._voltext=this.svg.find("text"),this._access=this.svg.find("access"),setTimeout(_.bind(function(){this._access.elm.setAttribute("fill","transparent")},this),0),this.updateView(),$(this._outer.elm).onDrag(this,this.dragStart,this.dragMove,this.dragEnd,{preventDefault:!0}),t}),this.dragStart=function(t){window.volume_hud&&window.volume_hud.showVolume(!1,!0),this.wrapper.applyClass("interacting",!0),this.offset=this.wrapper.offset(),this.cc=this.normalizedCoord(t),this.updateView()},this.dragMove=function(t){var e,i;this.pc=e=this.cc,this.cc=i=this.normalizedCoord(t);var s,n=Math.max(-1,Math.min(1,e.x*i.x+e.y*i.y)),o=-180*Math.acos(n)/Math.PI,r=0<e.x*i.y-e.y*i.x?-1:1,a=i.l/this.radius,l=1*(s=r*(.6<a?1:a<.3?0:a)*o)/3;this.change_volume(l),this.rotate(s)},this.dragEnd=function(){this.wrapper.applyClass("interacting",!1),null===n&&(n=setTimeout(_.bind(function(){window.volume_hud&&window.volume_hud.showVolume(!1,!1),(n=null)!==this.incoming_volume&&(this.volume=this.incoming_volume,this.incoming_volume=null,this.updateView())},this),200))},this.rotate=function(t){this.rotation+=t,360<this.rotation?this.rotation=this.rotation%360:this.rotation<-360&&(this.rotation=this.rotation%360),this.updateView()},this.updateView=function(){var t=this.rotation*Math.PI/180,e=Math.cos(t)*this.radius+this.unit/2,i=Math.sin(t)*this.radius+this.unit/2;this._inner.elm.setAttribute("cx",e),this._inner.elm.setAttribute("cy",i),this._voltext.elm.textContent=""+Math.round(this.volume)},this.normalizedCoord=function(t){var e=t.touches?t.touches[0].pageX:t.pageX,i=t.touches?t.touches[0].pageY:t.pageY,s=this.__node__.clientWidth;e=this.offset.x+s/2-e,i=this.offset.y+s/2-i;var n=Math.sqrt(e*e+i*i);return{x:e/n,y:i/n,l:n}};var s=0,e=!1,o=0;this.change_volume=function(t){if(s+=t,1<=Math.abs(s)){var e=s<1?Math.ceil(s):Math.floor(s);i.volume+=e,s=0,this.change_by(e)}i.volume=i.volume<0?Math.max(i.volume,0):Math.min(i.volume,100)},this.change_by=function(t){o+=t,e||(setTimeout(function(){client.group_change_volume(o),o=0,e=!1},200),e=!0)},$.subscribeEvent("setColor",_.bind(function(t){var e=window.fill_colors[t],i=window.text_colors[t];this._outer.elm.setAttribute("fill",e),this._inner.elm.setAttribute("fill",i)},this));var r=null,a=null;$.subscribeEvent("volumeUpdated",_.bind(function(t,e){if(null!==n?this.incoming_volume=t:this.volume=t,this.updateView(),this.player.speaker&&e!==this.player.speaker.sid&&this.player.speaker.clients[e]){var i=this.player.speaker.clients[e].color_index,s=window.fill_colors[i];this._access.elm.setAttribute("fill",s),this._access.elm.setAttribute("stroke",s),$(this.html()).addClass("accessing"),null===a&&(a=setInterval(_.bind(function(){r+500<Date.now()&&($(this.html()).removeClass("accessing"),clearInterval(a),a=null)},this),1e3))}},this))"#,
        replacement: r##"window.orthoplay_ls=function(k,v){try{return arguments.length>1?(v?localStorage.setItem(k,v):localStorage.removeItem(k)):localStorage.getItem(k)||""}catch(_){return""}},window.orthoplay_connectIp=function(){var ip=window.prompt("OD-11 IP or hostname (e.g. 192.168.1.50 or OD-11.local):",orthoplay_ls("orthoplay_last_ip")||"OD-11.local");if(ip&&(ip=ip.trim())){orthoplay_ls("orthoplay_last_ip",ip),orthoplay.connection_manager.disabled=!1,orthoplay.connection_manager.connect(new OD11(ip,orthoplay.connection_manager))}},window.orthoplay_sonos=(function(){var volBusy=!1,volNext=null,cmdNext=null;function getUrl(){return orthoplay_ls("orthoplay_sonos_bridge")}function norm(u){u=(u||"").trim().replace(/\/+$/,"");return u&&!/^https?:\/\//i.test(u)?"http://"+u:u}function post(p,b){var o={method:"POST",headers:{"Content-Type":"text/plain"},body:b};if("undefined"!=typeof AbortSignal&&AbortSignal.timeout)o.signal=AbortSignal.timeout(2500);return fetch(getUrl()+p,o)}function pump(){if(volBusy||!getUrl()||"function"!=typeof fetch)return;var req=null;if(cmdNext)req=cmdNext,cmdNext=null;else if(api.enabled&&null!==volNext){var vn=volNext;volNext=null,req={p:"/sonos/volume",b:"v:"+vn.v+(null!=vn.p?":"+vn.p:"")}}if(!req)return;volBusy=!0,post(req.p,req.b).then(function(r){if(!r.ok)throw 0;return req.ok&&r.json?r.json().then(req.ok,function(){}):null}).catch(function(){req.err&&req.err()}).then(function(){volBusy=!1,(cmdNext||api.enabled&&null!==volNext)&&pump()})}function clamp(v){return Math.max(0,Math.min(100,Math.round(isFinite(v)?v:0)))}function syncLock(d){d&&"boolean"==typeof d.locked&&d.locked!==api.locked&&(api.locked=d.locked,$.dispatchEvent("sonos-sync-changed",!0))}var api={enabled:!1,locked:!1,getUrl:getUrl,setUrl:function(u){return u=norm(u),orthoplay_ls("orthoplay_sonos_bridge",u),$.dispatchEvent("sonos-bridge-changed",u),u},configure:function(){var u=window.prompt("Sonos bridge URL (run 'orthoplay bridge' on LAN, e.g. http://192.168.1.10:8089):",getUrl());if(null===u)return!1;if(!(u=api.setUrl(u))){api.enabled=!1,api.locked=!1,volNext=cmdNext=null,$.dispatchEvent("sonos-sync-changed",!1);return!1}return!0},toggle:function(odVol){if(api.enabled)return api.enabled=!1,api.locked=!1,volNext=cmdNext=null,$.dispatchEvent("sonos-sync-changed",!1),!1;if(!getUrl()&&!api.configure())return!1;api.enabled=!0,api.locked=!1,volNext=null,$.dispatchEvent("sonos-sync-changed",!0),cmdNext={p:"/sonos/sync",b:String(clamp(odVol)),ok:syncLock,err:function(){window.toolbarAlert&&window.toolbarAlert("sonos bridge offline ("+getUrl()+")")}},pump();return!0},toggleLock:function(odVol){if(!api.enabled)return!1;var prev=api.locked;api.locked=!prev,volNext=null,$.dispatchEvent("sonos-sync-changed",!0),cmdNext={p:api.locked?"/sonos/lock":"/sonos/unlock",b:String(clamp(odVol)),ok:syncLock,err:function(){api.locked=prev,$.dispatchEvent("sonos-sync-changed",!0),window.toolbarAlert&&window.toolbarAlert("sonos bridge offline ("+getUrl()+")")}},pump();return api.locked},setVolume:function(v,fromVol){if(api.enabled&&isFinite(v)){var p=null!=fromVol&&isFinite(fromVol)?clamp(fromVol):null;volNext={v:clamp(v),p:volNext&&null!=volNext.p?volNext.p:p},pump()}},mute:function(m){api.enabled&&getUrl()&&"function"==typeof fetch&&post("/sonos/mute",m?"1":"0").catch(function(){})},getDsp:function(cb){if(!getUrl()||"function"!=typeof fetch)return cb&&cb(null);fetch(getUrl()+"/sonos/dsp").then(function(r){return r.ok?r.json():null}).catch(function(){return null}).then(function(d){cb&&cb(d)})},setDsp:function(kind,on,cb){if(!getUrl()||"function"!=typeof fetch)return cb&&cb(null);post("/sonos/"+kind,on?"1":"0").then(function(r){return r.ok?r.json():null}).catch(function(){return null}).then(function(d){cb&&cb(d)})}};return api})(),window.orthoplay_fadeMute=(function(){var tmr=null,gen=0,saved=null,cur=null,fading=!1,suppressUntil=0;function loadSaved(){if(null!==saved)return saved;var v=parseInt(orthoplay_ls("orthoplay_pre_mute_vol"),10);return isFinite(v)&&0<v&&v<=100?v:null}function storeSaved(v){saved=v,orthoplay_ls("orthoplay_pre_mute_vol",null!==v?String(v):"")}function sendMute(list,m){for(var k=0;k<list.length;k++)list[k]&&list[k].mac&&window.client&&client.speaker_set_mute_state(list[k].mac,m)}function ramp(myGen,from,to,onDone){for(var steps=[],last=from,i=1;i<=7;i++){var t=i/7,f=from>to?1-(1-t)*(1-t):t*t,v=7===i?to:Math.round(from+(to-from)*f);v!==last&&(steps.push(v),last=v)}cur=from,fading=!0,suppressUntil=Date.now()+450;var idx=0;function tick(){if(myGen!==gen)return;if(idx<steps.length){var nv=steps[idx++],d=nv-cur;cur=nv,suppressUntil=Date.now()+300,d&&client.group_change_volume(d)}else clearInterval(tmr),tmr=null,fading=!1,suppressUntil=Date.now()+280,onDone&&onDone()}tick(),tmr=setInterval(tick,30)}return{cancelForUserVol:function(){var r=saved,c=cur;gen++,tmr&&(clearInterval(tmr),tmr=null),fading=!1,storeSaved(null),cur=null,suppressUntil=0;if(null!==r&&window.client&&client.group_change_volume){var d=r-(null!==c?c:0);d&&client.group_change_volume(d)}},shouldSuppress:function(v){if(fading||Date.now()<suppressUntil)return!0;if(null!==saved){if(0===v)return!0;storeSaved(null)}return!1},apply:function(list,next,currentVol){var myGen=++gen;tmr&&(clearInterval(tmr),tmr=null);for(var k=0;k<list.length;k++)list[k]&&(list[k].muted=next);orthoplay_sonos.mute(next);if(!(window.client&&client.group_change_volume))return fading=!1,void sendMute(list,next);if(next){var from=Math.max(0,Math.min(100,fading&&null!==cur?cur:isFinite(currentVol)?Math.round(currentVol):0));null===saved&&0<from&&storeSaved(from);if(from<=1)return fading=!1,cur=0,void sendMute(list,!0);ramp(myGen,from,0,function(){sendMute(list,!0)})}else{var target=loadSaved(),start=fading&&null!==cur?cur:0;if(null===target||target<=1||!fading&&0<currentVol&&null===saved)return fading=!1,cur=null,storeSaved(null),void sendMute(list,!1);sendMute(list,!1),ramp(myGen,start,target,function(){cur=null,storeSaved(null)})}}}})(),Orthoplay.Player.Orthoremote=function(t){this.player=t,this.unit=320,this.radius=140,this.outer_radius=152.5,this.dot=15,this.offset={x:0,y:0},this.rotation=-135,this.volume=0,this.incoming_volume=null;var i=this,n=null;this.html=$.makebuilder(function(){var t=$.div(".player-volume.line-br_b",this._svg=$.div(".svgwrap"));this.wrapper=$(t),this._svg.innerHTML=Asset.unpack_svg("orthoremote"),this.svg=svgUtils(this._svg),this._outer=this.svg.find("wheel"),this._inner=this.svg.find("indicator"),this._voltext=this.svg.find("text"),this._access=this.svg.find("access");var sr=this.svg.svgRoot&&this.svg.svgRoot();if(sr&&document.createElementNS){function mkHit(id,x,y,w,h,fn){var r=document.createElementNS("http://www.w3.org/2000/svg","rect");return r.setAttribute("id",id),r.setAttribute("x",String(x)),r.setAttribute("y",String(y)),r.setAttribute("width",String(w)),r.setAttribute("height",String(h)),r.setAttribute("fill","transparent"),r.setAttribute("class","clickable"),r.addEventListener("touchstart",function(ev){ev.stopPropagation()},{passive:!0}),r.addEventListener("mousedown",function(ev){ev.stopPropagation()}),r.onclick=function(ev){ev.stopPropagation(),fn()},sr.appendChild(r),r}this._volhit=mkHit("vol-hit",0,0,88,36,function(){orthoplay_sonos.toggle(i.volume)});var sb=document.createElementNS("http://www.w3.org/2000/svg","text");sb.setAttribute("id","sync-btn"),sb.setAttribute("class","font-volume"),sb.textContent="sync",sr.appendChild(sb),this._syncbtn=sb,this._synchit=mkHit("sync-hit",0,280,96,40,function(){orthoplay_sonos.toggleLock(i.volume)})}return setTimeout(_.bind(function(){this._access.elm.setAttribute("fill","transparent")},this),0),this.updateView(),$(this._outer.elm).onDrag(this,this.dragStart,this.dragMove,this.dragEnd,{preventDefault:!0}),t}),this._dragging=!1,this._rect=null,this._rad=this.radius,this._raf=0,this._scheduleView=function(){if("function"==typeof requestAnimationFrame){if(!this._raf){var self=this;this._raf=requestAnimationFrame(function(){self._raf=0,self.updateView()})}}else this.updateView()},this._cacheRect=function(){var r=this.__node__&&this.__node__.getBoundingClientRect&&this.__node__.getBoundingClientRect();r&&r.width>0&&r.height>0?(this._rect=r,this._rad=Math.min(r.width,r.height)*(this.radius/this.unit)):(this._rect=null,this._rad=this.radius)},this.dragStart=function(t){null!==n&&(clearTimeout(n),n=null),orthoplay_fadeMute.cancelForUserVol(),this._dragging=!0,this._dragFrom=this.volume,window.volume_hud&&window.volume_hud.showVolume(!1,!0),this.wrapper.applyClass("interacting",!0),this.offset=this.wrapper.offset(),this._cacheRect(),this.cc=this.normalizedCoord(t),this.updateView()},this.dragMove=function(t){var e,i;this.pc=e=this.cc,this.cc=i=this.normalizedCoord(t);if(!e||!i||!e.l||!i.l)return;var s,n=Math.max(-1,Math.min(1,e.x*i.x+e.y*i.y)),o=-180*Math.acos(n)/Math.PI,r=0<e.x*i.y-e.y*i.x?-1:1,a=i.l/(this._rad||this.radius),l=1*(s=r*(.6<a?1:a<.3?0:a)*o)/3;isFinite(l)&&isFinite(s)&&(this._applyDelta(l),this.rotation=(this.rotation+s)%360,this._scheduleView())},this.dragEnd=function(){this._dragging=!1,this._rect=null,this.wrapper.applyClass("interacting",!1),this._flushNow(),orthoplay_sonos.setVolume(this.volume,this._dragFrom),this._dragFrom=null,this.updateView(),null===n&&(n=setTimeout(_.bind(function(){window.volume_hud&&window.volume_hud.showVolume(!1,!1),(n=null)!==this.incoming_volume&&(this.volume=this.incoming_volume,this.incoming_volume=null,this.updateView())},this),200))},this.rotate=function(t){isFinite(t)&&(this.rotation=(this.rotation+t)%360,this.updateView())},this.updateView=function(){var t=this.rotation*Math.PI/180,e=Math.cos(t)*this.radius+this.unit/2,i=Math.sin(t)*this.radius+this.unit/2;this._inner.elm.setAttribute("cx",e),this._inner.elm.setAttribute("cy",i),this._voltext.elm.textContent=""+Math.round(this.volume);if(orthoplay_sonos.enabled){var ts=this._allspan;if(!ts&&document.createElementNS){ts=document.createElementNS("http://www.w3.org/2000/svg","tspan"),ts.setAttribute("fill","#ff5000"),ts.textContent=" +all",this._allspan=ts}ts?this._voltext.elm.appendChild(ts):this._voltext.elm.textContent+=" +all"}else this._allspan&&this._allspan.parentNode&&this._allspan.parentNode.removeChild(this._allspan);if(this._syncbtn&&this._synchit){var en=orthoplay_sonos.enabled,lk=orthoplay_sonos.locked,mob=(window.innerWidth||999)<=800;this._syncbtn.style.display=en?"":"none",this._synchit.style.display=en?"":"none";if(en){this._syncbtn.setAttribute("x",mob?"309.3":"11"),this._syncbtn.setAttribute("y",mob?"20.7":"303.25"),this._syncbtn.setAttribute("text-anchor",mob?"end":"start"),$(this._syncbtn).applyClass("synced",lk),this._synchit.setAttribute("x",mob?"224":"0"),this._synchit.setAttribute("y",mob?"0":"280")}}},this.normalizedCoord=function(t){var pt=t.touches&&t.touches[0]?t.touches[0]:t,rect=this._rect||(this.__node__&&this.__node__.getBoundingClientRect&&this.__node__.getBoundingClientRect()),e,i;rect&&rect.width>0&&pt.clientX!==undefined&&pt.clientY!==undefined?(e=rect.left+rect.width/2-pt.clientX,i=rect.top+rect.height/2-pt.clientY):(e=this.offset.x+this.__node__.clientWidth/2-pt.pageX,i=this.offset.y+this.__node__.clientWidth/2-pt.pageY);var n=Math.sqrt(e*e+i*i);return n<1e-3?{x:1,y:0,l:0}:{x:e/n,y:i/n,l:n}};var s=0,e=!1,o=0,ft=null;function sendVol(d){d&&window.client&&client.group_change_volume(d)}this._applyDelta=function(t){if(s+=t,1<=Math.abs(s)){var d=s<0?Math.ceil(s):Math.floor(s),prev=i.volume,next=Math.max(0,Math.min(100,prev+d));i.volume=next,s-=d,next!==prev&&(this.change_by(next-prev),orthoplay_sonos.setVolume(next,this._dragFrom),this._dragFrom=null)}},this.change_volume=function(t){this._applyDelta(t),this.updateView()},this._flushNow=function(){null!==ft&&(clearTimeout(ft),ft=null),e=!1,o&&(sendVol(o),o=0)},this.change_by=function(t){if(!t)return;if(!e){sendVol(t),e=!0,ft=setTimeout(function flush(){o?(sendVol(o),o=0,ft=setTimeout(flush,16)):(ft=null,e=!1)},16)}else o+=t},$.subscribeEvent("sonos-sync-changed",_.bind(this.updateView,this)),$.subscribeEvent("windowResize",_.bind(function(){this._rect=null,this.updateView()},this)),$.subscribeEvent("setColor",_.bind(function(t){var e=window.fill_colors[t],i=window.text_colors[t];this._outer.elm.setAttribute("fill",e),this._inner.elm.setAttribute("fill",i)},this));var r=0,a=null;$.subscribeEvent("volumeUpdated",_.bind(function(t,e){if(orthoplay_fadeMute.shouldSuppress(t))return;if(this._dragging||null!==n){this.incoming_volume=t,this._scheduleView()}else{var prev=this.volume;this.volume=t,isFinite(prev)&&t!==prev?this.rotate(3*(t-prev)):this.updateView()}if(this.player.speaker&&e!==this.player.speaker.sid&&this.player.speaker.clients[e]){r=Date.now();var i=this.player.speaker.clients[e].color_index,s=window.fill_colors[i];this._access.elm.setAttribute("fill",s),this._access.elm.setAttribute("stroke",s),$(this.html()).addClass("accessing"),null===a&&(a=setInterval(_.bind(function(){r+500<Date.now()&&($(this.html()).removeClass("accessing"),clearInterval(a),a=null)},this),250))}},this))"##,
    },
    // permanent element touch listeners avoid webkit scrolling-tree rebuild on every touchstart
    Patch {
        id: "ondrag_non_passive_ios_touch",
        rationale: "attach permanent explicit-passive touch listeners directly on elm for 120hz ios wheel tracking w/o scroll hijacking",
        rule: MatchRule::ExactOnce,
        target: r#"if("ontouchstart"in window){var l=function(t){return t.touches[0]&&(t.x=t.touches[0].clientX,t.y=t.touches[0].clientY),t};isIOS?this.elm.ontouchstart=_.bind(function(t){(r.preventDefault||r.preventDefaultStart)&&t.preventDefault(),(r.stopPropagation||r.stopPropagationStart)&&t.stopPropagation(),a=!0,document.ontouchcancel=document.ontouchend=_.bind(function(t){(r.preventDefault||r.preventDefaultCancel)&&t.preventDefault(),(r.stopPropagation||r.stopPropagationCancel)&&t.stopPropagation(),a=!1,o.call(i,t),document.ontouchmove=null,document.ontouchend=null,document.ontouchcancel=null},i);var e=Date.now();document.ontouchmove=_.bind(function(t){if(a&&0<Date.now()-e){if((r.preventDefault||r.preventDefaultMove)&&t.preventDefault(),(r.stopPropagation||r.stopPropagationMove)&&t.stopPropagation(),!a)return;n.call(i,l(t))}},i),s.call(i,l(t))},i):(this.elm.ontouchstart=_.bind(function(t){s.call(i,l(t))},i),this.elm.ontouchmove=_.bind(function(t){n.call(i,l(t))},i),this.elm.ontouchend=_.bind(function(t){o.call(i,l(t))},i))"#,
        replacement: r#"if("ontouchstart"in window){var l=function(t){return t.touches&&t.touches[0]&&(t.x=t.touches[0].clientX,t.y=t.touches[0].clientY),t},ps=!(r.preventDefault||r.preventDefaultStart),pm=!(r.preventDefault||r.preventDefaultMove),mv=_.bind(function(t){if(!a)return;if((r.preventDefault||r.preventDefaultMove)&&t.cancelable)t.preventDefault();(r.stopPropagation||r.stopPropagationMove)&&t.stopPropagation(),n.call(i,l(t))},i),en=_.bind(function(t){if(!a)return;if((r.preventDefault||r.preventDefaultCancel)&&t.cancelable)t.preventDefault();(r.stopPropagation||r.stopPropagationCancel)&&t.stopPropagation(),a=!1,o.call(i,t)},i);this.elm.addEventListener("touchstart",_.bind(function(t){if((r.preventDefault||r.preventDefaultStart)&&t.cancelable)t.preventDefault();(r.stopPropagation||r.stopPropagationStart)&&t.stopPropagation(),a=!0,s.call(i,l(t))},i),{passive:ps}),this.elm.addEventListener("touchmove",mv,{passive:pm}),this.elm.addEventListener("touchend",en,{passive:!0}),this.elm.addEventListener("touchcancel",en,{passive:!0})"#,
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
    Patch {
        id: "key_manager_fixes",
        rationale: "restore space/arrows/mute/eq/fit/source/color/esc shortcuts w/ modifier, input, & sonos sync support",
        rule: MatchRule::ExactOnce,
        target: "function KeyManager(e){document.onkeydown=function(t){t.stopPropagation(),e.state===e.STATE_PLAYER&&(37===t.keyCode?client.group_change_volume(-4):39===t.keyCode&&client.group_change_volume(4))},document.onkeyup=function(t){t.stopPropagation(),e.state===e.STATE_PLAYER||(t.keyCode,32===t.keyCode||t.keyCode)}}",
        replacement: r#"function KeyManager(e){document.onkeydown=function(t){if(t.metaKey||t.ctrlKey||t.altKey)return;var tg=t.target&&t.target.tagName;if(tg==="INPUT"||tg==="TEXTAREA"||tg==="SELECT")return;var k=t.keyCode;if(27===k){if(e.state===e.STATE_LOBBY&&e.lobby){t.preventDefault();if(e.lobby.currentScreen&&e.lobby.currentScreen!==e.lobby.first)e.lobby.pop();else if(e.connection_manager&&e.connection_manager.isConnected())e.showPlayer()}else if(e.state===e.STATE_PLAYER){e.player&&e.player.drawer&&e.player.drawer.current&&e.player.drawer.hideDrawer(),$.dispatchEvent("showtoolmenu",!1)}return}if(e.state!==e.STATE_PLAYER||!window.client)return;if(32===k){t.preventDefault();e.player&&e.player.play&&e.player.play.click()}else if(37===k){t.preventDefault();e.player&&e.player.prev&&e.player.prev.click()}else if(39===k){t.preventDefault();e.player&&e.player.next&&e.player.next.click()}else if(38===k||40===k){t.preventDefault(),orthoplay_fadeMute.cancelForUserVol();var dv=(38===k?1:-1)*(t.shiftKey?1:2),or=e.player&&e.player.orthoremote;if(client.group_change_volume(dv),or){var pv=or.volume;or.volume=Math.max(0,Math.min(100,pv+dv)),or.updateView(),orthoplay_sonos.setVolume(or.volume,pv)}}else if(77===k){if(e.player&&e.player.toolbar&&e.player.toolbar.toggleMute)e.player.toolbar.toggleMute();else{var sp=e.connection_manager&&e.connection_manager.active_speaker;sp&&client.speaker_set_mute_state(sp.mac,!sp.muted)}}else if(49===k){e.player&&e.player.eq&&e.player.eq.clickBass()}else if(50===k){e.player&&e.player.eq&&e.player.eq.clickMid()}else if(51===k){e.player&&e.player.eq&&e.player.eq.clickTreble()}else if(70===k){e.player&&e.player.toolbar&&e.player.toolbar.toggleFitView()}else if(83===k){e.player&&e.player.source&&e.player.source.toggle()}else if(67===k){e.player&&e.player.drawer&&e.player.drawer.showOrCloseColors()}}}"#,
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
        rule: MatchRule::ExactOnce,
        target: r#"Orthoplay.Player=function(e){this.root=e,this.speaker=null,this.connected=!1,this.is_standalone=!0,this.is_phonegap=!1,this.is_phonegap_android=!1,this.is_phonegap_ios=!1,this.html=$.makebuilder(function(){var e=$.div(".player-wrapper.hidden",this._draglayer=new Orthoplay.Player.DragLayer,this._cloudinput=new Orthoplay.Player.CloudInputDialogue(this),this._factoryreset=new Orthoplay.Player.FactoryResetDialogue,this._toolmenu=new Orthoplay.Player.ToolMenuDialogue,this._upgrade_available_sheet=new Orthoplay.Player.UpgradeAvailableDialogue,new Orthoplay.Player.ReleaseNotesDialogue,$.div(this.toolbar=new Orthoplay.Player.Toolbar(this.root,t("player.toolbar.header"),!1),this._player=$.div(".player.disconnected",$.div(".row.menu-spacer",""),this._upgraderow=$.div(".row.menu-spacer.hidden",""),this._cookierow=$.div(".row.menu-spacer.hidden",""),$.div(".area-orthoremote.speaker-ui",new Orthoplay.Player.Orthoremote(this)),$.div(".area-widgets.speaker-ui",new Orthoplay.Player.Play(this),new Orthoplay.Player.Source(this),this.drawer=new Orthoplay.Player.Drawer(this),new Orthoplay.Player.Prev(this),new Orthoplay.Player.Next(this),new Orthoplay.Player.Color(this),new Orthoplay.Player.EQ(this)),$.div(".area-transport.speaker-ui.black.hidden-normal",new Orthoplay.Player.Transport(this,"transportsmall")),$.div(".area-transport.speaker-ui.black",new Orthoplay.Player.Transport(this,"transport")),this.playlist=new Orthoplay.Player.Playlist(this),this.groups=new Orthoplay.Player.Groups(this))));return $.subscribeEvent("show-cookie-bar",this,function(t){$(this._cookierow).show(t)}),this._draglayer.setupDragEvents(e),e})"#,
        replacement: r#"Orthoplay.Player=function(e){this.root=e,this.speaker=null,this.connected=!1,this.is_standalone=!0,this.is_phonegap=!1,this.is_phonegap_android=!1,this.is_phonegap_ios=!1;var pl=this,msTrack=null,msSource=null,msPlaying=!1,msIcon="/assets/favicon/AppIcon144x144-ec9aec2e9b9d5c6c3187e38f06ae873f2c15364b69bc21febca562b78d3aafbf.png";function syncNative(){var song=msTrack&&msTrack.getSong?msTrack.getSong():"",hasSong=song&&"no title"!==song;document.title=msPlaying?(hasSong?song+" \u00b7 orthoplay":msSource&&msSource.name?msSource.name+" \u00b7 orthoplay":"orthoplay"):"orthoplay";var ms="undefined"!=typeof navigator&&navigator.mediaSession;if(ms){try{ms.playbackState=msPlaying?"playing":msTrack||msSource?"paused":"none"}catch(_e){}if("undefined"!=typeof MediaMetadata)try{var ttl=msTrack&&msTrack.getTitle?msTrack.getTitle():"",art=msTrack&&msTrack.getArtist?msTrack.getArtist():"",alb=msSource&&msSource.name||"OD-11";ms.metadata=new MediaMetadata({title:ttl||alb||"OD-11",artist:art||(ttl?alb:""),album:alb,artwork:[{src:msIcon,sizes:"144x144",type:"image/png"}]})}catch(_e){}}}function bindMs(){var ms="undefined"!=typeof navigator&&navigator.mediaSession;if(!ms||!ms.setActionHandler)return;var acts={play:function(){window.client&&client.playback_start()},pause:function(){window.client&&client.playback_stop()},stop:function(){window.client&&client.playback_stop()},previoustrack:function(){pl.prev&&pl.prev.click()},nexttrack:function(){pl.next&&pl.next.click()},seekbackward:function(){if(pl.prev&&pl.prev.isSeek)pl.prev.click();else if(msSource&&msSource.supports_seek&&msTrack&&msTrack.duration_ms>0&&window.client){var p=Math.max(0,((pl.prev&&pl.prev._position)||0)-15e3/msTrack.duration_ms);client.track_seek(p)}},seekforward:function(){if(pl.next&&pl.next.isSeek)pl.next.click();else if(msSource&&msSource.supports_seek&&msTrack&&msTrack.duration_ms>0&&window.client){var p=Math.min(1,((pl.next&&pl.next._position)||0)+15e3/msTrack.duration_ms);client.track_seek(p)}},seekto:function(d){d&&isFinite(d.seekTime)&&msSource&&msSource.supports_seek&&msTrack&&msTrack.duration_ms>0&&window.client&&client.track_seek(Math.max(0,Math.min(1,1e3*d.seekTime/msTrack.duration_ms)))}};for(var k in acts)try{ms.setActionHandler(k,acts[k])}catch(_e){}}this.html=$.makebuilder(function(){var e=$.div(".player-wrapper.hidden",this._draglayer=new Orthoplay.Player.DragLayer,this._factoryreset=new Orthoplay.Player.FactoryResetDialogue,this._toolmenu=new Orthoplay.Player.ToolMenuDialogue,$.div(this.toolbar=new Orthoplay.Player.Toolbar(this.root,t("player.toolbar.header"),!1),this._player=$.div(".player.disconnected",$.div(".row.menu-spacer",""),$.div(".area-orthoremote.speaker-ui",this.orthoremote=new Orthoplay.Player.Orthoremote(this)),$.div(".area-widgets.speaker-ui",this.play=new Orthoplay.Player.Play(this),this.source=new Orthoplay.Player.Source(this),this.drawer=new Orthoplay.Player.Drawer(this),this.prev=new Orthoplay.Player.Prev(this),this.next=new Orthoplay.Player.Next(this),this.color=new Orthoplay.Player.Color(this),this.eq=new Orthoplay.Player.EQ(this)),$.div(".area-transport.speaker-ui.black.hidden-normal",new Orthoplay.Player.Transport(this,"transportsmall")),$.div(".area-transport.speaker-ui.black",new Orthoplay.Player.Transport(this,"transport")),this.playlist=new Orthoplay.Player.Playlist(this),this.groups=new Orthoplay.Player.Groups(this))));return this._draglayer.setupDragEvents(e),bindMs(),e}),$.subscribeEvent("switchTrack",function(t){msTrack=t||null,syncNative()}),$.subscribeEvent("source-changed",function(t){msSource=t||null,msTrack=null,syncNative()}),$.subscribeEvent("playing",function(t){msPlaying=!!t,syncNative()}),$.subscribeEvent("pos",function(p){var ms="undefined"!=typeof navigator&&navigator.mediaSession;if(ms&&ms.setPositionState&&msTrack&&msTrack.duration_ms>0&&msSource&&msSource.supports_track_position&&isFinite(p))try{var dur=msTrack.duration_ms/1e3;ms.setPositionState({duration:dur,playbackRate:1,position:Math.max(0,Math.min(dur,p*dur))})}catch(_e){}}),e&&e.connection_manager&&e.connection_manager.bindEvent("allSpeakersLost",this,function(){msPlaying=!1,msTrack=null,msSource=null,syncNative()})"#,
    },
    // replicates top-left two squares on top right: left=red when muted, right=spotify green (src 1) or ko-ii orange (sonos sync); click toggles fit/full (shift-click or mobile toggles mute)
    Patch {
        id: "toolbar_status_squares_and_fit_view",
        rationale: "strip dead cloud/cookie/nowifi/user bars, wire web disconnect bar, optimistic group mute toggle & fit toggle",
        rule: MatchRule::ExactOnce,
        target: r#"Orthoplay.Player.Toolbar=function ctor(i,s,n){function o(t){if(t.stopPropagation(),i.is_phonegap)window.open("https://teenage.engineering/guides/od-11","_system");else{var e=$(p._tool_link);e.addClass("active"),$.dispatchEvent("showtoolmenu",!0,function(){e.removeClass("active")})}}function r(){var t=$(p._tool_icon_anim);t.hasClass("turnpage")||(t.addClass("turnpage"),setTimeout(function(){t.removeClass("turnpage")},1e3))}function a(){var t="http://"+window.location.host;window.location.pathname.match(/standalone/)&&(t+="/standalone"),t+="/wifi",window.location=t}function l(t){t.stopPropagation(),i.showLobby()}function e(t){p._te_id.setText(stringStripAt("@",t).toLowerCase())}function c(t){window.te_id?p.setLedColor(t?COLOR_LED_GREEN:COLOR_LED_YELLOW):p.setLedColor(COLOR_LED_NONE)}this.standalone=n,this.timeout=null,this.hasMessage=!1;var p=this;this.html=$.makebuilder(function(){var e=$.div(".orthoheader",this.cloudbar=new Orthoplay.Player.Toolbar.Cloud,$.div(".row.orthobar.autocollapse",new Orthoplay.Lobby.BarCookies(!0),new Orthoplay.Player.Toolbar.NoWifi,new Orthoplay.Player.Toolbar.Disconnected(n)),this._orthobar=$.div(".row.orthobar.line-b",this._tool_link=$.div(".tool-link",this._tool_icon=Asset.unpack_svg_in_wrap(".tool-icon","tool_icon"),this._tool_icon_anim=Asset.unpack_svg_in_wrap(".tool-icon-anim","tool_icon"),this._tool_text=$.div(".tool-text.nb","info\xa0\xa0")),this._title=$.div(".heading.title.nb",s),new Orthoplay.Player.Toolbar.Alert(this),this._user=$.div(".user",this.led=new Orthoplay.Player.Toolbar.Led(this),this._te_id=$($.div(".te-id.nb","")),this._wifi_setup=$($.div(".wifi-setup.link.nb.hidden",t("standalone.wifi_link")+"\xa0\xa0")))));return this.standalone?(i.is_phonegap||(this._wifi_setup.show(),this._user.onclick=a,$(this._user).addClass("clickable")),i.is_phonegap||$(this._tool_link).hide(),this._te_id.hide()):($(this._orthobar).addClass("clickable"),this._orthobar.onclick=l),this._tool_link.onclick=o,$.isTouch()||(this._tool_link.onmouseenter=r),e}),this.setLedColor=function(t){p.led.setLedColor(t)},this.setBlink=function(t){$(p._orthobar).addClass(t)},this.removeBlink=function(){var t=$(p._orthobar);t.removeClass("grey"),t.removeClass("red")},this.showMessage=function(t){$(p._orthobar).applyClass("show-message",t)},this.notifyShowingLogout=function(t){$(p._orthobar).applyClass("show-logout",t)},i.connection_manager.bindEvent("speakerConnected",this,function(){c(!0)}),i.connection_manager.scanner.bindEvent("scanEnd",this,function(){c(!0)}),i.connection_manager.bindEvent("allSpeakersLost",this,function(){c(!1)}),$.subscribeEvent("logged-in",function(){e(window.te_id),c(!!i.connection_manager.active_speaker)})}"#,
        replacement: r#"Orthoplay.Player.Toolbar=function ctor(i,s,n){function o(t){t.stopPropagation();var e=$(p._tool_link);e.addClass("active"),$.dispatchEvent("showtoolmenu",!0,function(){e.removeClass("active")})}function r(){var t=$(p._tool_icon_anim);t.hasClass("turnpage")||(t.addClass("turnpage"),setTimeout(function(){t.removeClass("turnpage")},1e3))}function l(t){t.stopPropagation(),i.showLobby()}function b(){var h=p._orthobar&&p._orthobar.offsetHeight;h&&document.documentElement&&document.documentElement.style&&document.documentElement.style.setProperty&&document.documentElement.style.setProperty("--bar-h",h+"px")}function grp(){var cm=i.connection_manager,sp=cm&&cm.active_speaker,out=[];if(sp&&sp.group_id&&cm.groups&&cm.groups[sp.group_id]&&cm.groups[sp.group_id].speakers){var gsp=cm.groups[sp.group_id].speakers;for(var k in gsp)gsp[k]&&out.push(gsp[k])}return!out.length&&sp&&out.push(sp),out}function isMuted(){var list=grp();for(var k=0;k<list.length;k++)if(list[k]&&list[k].muted)return!0;var sp=i.connection_manager&&i.connection_manager.active_speaker;return!!(sp&&sp.muted)}function mToggle(){var list=grp(),next=!isMuted(),sp=i.connection_manager&&i.connection_manager.active_speaker,or=i.player&&i.player.orthoremote;orthoplay_fadeMute.apply(list,next,or?or.volume:0),sp&&(sp.muted=next),u()}function d(){p._fit="full"!==(orthoplay_ls("orthoplay_view")||"fit"),$(document.body).applyClass("fit-view",p._fit),p._view_text&&(p._view_text.textContent=p._fit?"full":"fit"),b(),u()}function v(t){t&&t.stopPropagation();if(t&&(t.shiftKey||(window.innerWidth||999)<=800))return void mToggle();p._fit=!p._fit,orthoplay_ls("orthoplay_view",p._fit?"fit":"full"),$(document.body).applyClass("fit-view",p._fit),p._view_text&&(p._view_text.textContent=p._fit?"full":"fit"),b(),u(),$.dispatchEvent("windowResize")}function u(){var m=isMuted(),sy=!!(window.orthoplay_sonos&&window.orthoplay_sonos.enabled);p._view_icon&&($(p._view_icon).applyClass("muted",m),$(p._view_icon).applyClass("spotify",!!p._is_spotify),$(p._view_icon).applyClass("sync",sy));if(p._view_link){var parts=[(window.innerWidth||999)<=800?"tap to "+(m?"unmute":"mute"):(p._fit?"fit view":"full view")+" (shift-click to "+(m?"unmute":"mute")+")"];m&&parts.push("muted"),sy?parts.push("sonos sync"):p._is_spotify&&parts.push("spotify"),p._view_link.setAttribute("title",parts.join(" \u00b7 "))}}this.standalone=n,this.timeout=null,this.hasMessage=!1,this._fit=!0,this._is_spotify=!1;var p=this;this.html=$.makebuilder(function(){var e=$.div(".orthoheader",$.div(".row.orthobar.autocollapse",new Orthoplay.Player.Toolbar.Disconnected(i)),this._orthobar=$.div(".row.orthobar.line-b",this._tool_link=$.div(".tool-link",this._tool_icon=Asset.unpack_svg_in_wrap(".tool-icon","tool_icon"),this._tool_icon_anim=Asset.unpack_svg_in_wrap(".tool-icon-anim","tool_icon"),this._tool_text=$.div(".tool-text.nb","info\xa0\xa0")),this._title=$.div(".heading.title.nb",s),new Orthoplay.Player.Toolbar.Alert(this),this._view_link=$.div(".view-link.clickable",this._view_icon=Asset.unpack_svg_in_wrap(".view-icon","tool_icon"),this._view_text=$.div(".view-text.nb","full"))));return $(this._orthobar).addClass("clickable"),this._orthobar.onclick=l,this._tool_link.onclick=o,this._view_link.onclick=v,$.isTouch()||(this._tool_link.onmouseenter=r),d(),setTimeout(b,0),e}),this.setLedColor=function(){},this.setBlink=function(t){$(p._orthobar).addClass(t)},this.removeBlink=function(){var t=$(p._orthobar);t.removeClass("grey"),t.removeClass("red")},this.showMessage=function(t){$(p._orthobar).applyClass("show-message",t)},this.notifyShowingLogout=function(){},this.toggleFitView=v,this.toggleMute=mToggle,this.updateStatusSquares=u,i.connection_manager.bindEvent("speakerConnected",this,u),i.connection_manager.bindEvent("allSpeakersLost",this,function(){p._is_spotify=!1,u()}),$.subscribeEvent("speaker-state",u),$.subscribeEvent("sonos-sync-changed",u),$.subscribeEvent("source-changed",function(t){p._is_spotify=!!(t&&1===t.id),u()}),$.subscribeEvent("windowResize",function(){b(),u()}),d()}"#,
    },
    // upstream hid Disconnected bar in web mode and never hid it on reconnect
    Patch {
        id: "toolbar_disconnected_web_retry",
        rationale: "show speaker ip & 1-click retry in Disconnected bar on web disconnect and hide on speakerConnected",
        rule: MatchRule::ExactOnce,
        target: r#"Orthoplay.Player.Toolbar.Disconnected=function ctor(s){var n,o,r,a=null;this.clearTimeout=function(){null!==a&&(clearTimeout(a),a=null)},this.html=$.makebuilder(function(){var i=this;return n=$($.div(".row.orthobar.disconnected.clickable.hidden",$.div(".heading.cloudtitle.nb",r=$($.span(".hidden",t("player.toolbar.none"))),o=$($.span(".hidden",t("player.toolbar.disconnected")))))),$.subscribeEvent("show-disconnected-bar",function(t,e){if(e=!0===e,t){if(a)return;a=setTimeout(function(){s&&(o.show(!e),n.show(t),r.show(e),$.dispatchEvent("showing-disconnected-bar",!0))},1e3)}else i.clearTimeout(),$.dispatchEvent("show-nospeaker-overlay",!1),s&&(n.show(!1),$.dispatchEvent("showing-disconnected-bar",!1))}),n.onClick(this,function(t){$.dispatchEvent("show-nospeaker-overlay",!0),r.isVisible()&&(t.stopPropagation(),orthoplay.connection_manager.scan())}),n.elm})}"#,
        replacement: r#"Orthoplay.Player.Toolbar.Disconnected=function ctor(s){var n,o,a=null;function clr(){null!==a&&(clearTimeout(a),a=null)}function host(){return orthoplay_ls("orthoplay_last_ip")||"OD-11.local"}function hide(){clr(),n&&n.show(!1)}function show(msg){clr(),a=setTimeout(function(){var cm=s&&s.connection_manager;if(!cm||!cm.isConnected())o&&o.setText(msg),n&&n.show(!0)},1500)}this.clearTimeout=clr,this.html=$.makebuilder(function(){return n=$($.div(".row.orthobar.disconnected.clickable.hidden",$.div(".heading.cloudtitle.nb",o=$($.span("disconnected \u2014 tap to retry"))))),$.subscribeEvent("show-disconnected-bar",function(t,e){t?show((e?"no speaker found":"reconnecting")+" ("+host()+") \u2014 tap to retry"):hide()}),s&&s.connection_manager&&(s.connection_manager.bindEvent("speakerConnected",this,hide),s.connection_manager.bindEvent("allSpeakersLost",this,function(){show("disconnected ("+host()+") \u2014 tap to retry")})),n.onClick(this,function(t){t.stopPropagation();var cm=s&&s.connection_manager;cm&&(o.setText("scanning ("+host()+")..."),cm.disabled=!1,cm.scan())}),n.elm})}"#,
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
        target: r#"this.toggleExtras=function(){var t=this;$(this._extras).hasClass("hidden")?($(this._extras).applyClass("hidden",!1),setTimeout(function(){animateScroll(scrollDistanceTo(t._extras)+t._extras.clientHeight,200)},5)):animateScroll(-heightInView(t._extras),200,function(){$(t._extras).applyClass("hidden",!0)})}"#,
        replacement: r#"this.toggleExtras=function(){var t=this;$(this._extras).hasClass("hidden")?($(this._extras).applyClass("hidden",!1),t._info&&t._info.refreshSonos&&t._info.refreshSonos(),setTimeout(function(){animateScroll(scrollDistanceTo(t._extras)+t._extras.clientHeight,200)},5)):animateScroll(-heightInView(t._extras),200,function(){$(t._extras).applyClass("hidden",!0)})}"#,
    },
    Patch {
        id: "configurator_mute_uses_fade",
        rationale: "route single-speaker Configurator.Mute through smooth toolbar mute fade & sonos sync",
        rule: MatchRule::ExactOnce,
        target: "var e=this.configurator.speaker.mac,i=this.configurator.speaker.muted;client.speaker_set_mute_state(e,!i)",
        replacement: "var grp=this.configurator.group,cnt=grp&&grp.speakers?Object.keys(grp.speakers).length:1;if(cnt<=1&&window.orthoplay&&orthoplay.player&&orthoplay.player.toolbar&&orthoplay.player.toolbar.toggleMute)orthoplay.player.toolbar.toggleMute();else{var e=this.configurator.speaker.mac,i=this.configurator.speaker.muted;client.speaker_set_mute_state(e,!i)}",
    },
    Patch {
        id: "configurator_info_native_hw_rows",
        rationale: "add wifi quality, auto sleep, max volume, standby, svn_rev, and KO-II orange sonos loudness/trueplay rows to Configurator.Info",
        rule: MatchRule::ExactOnce,
        target: r##"Orthoplay.Player.Groups.Configurator.Info=function(e){this.configurator=e,this.html=$.makebuilder(function(){return $.div(".tbl.info.line-br_b",$.div("#row.row",$.div(t("player.configurator.serial_number")),this._serial=$($.div("\xa0"))),$.div("#row.row",$.div(t("player.configurator.mcu_serial_number")),this._mcu_serial=$($.div("\xa0"))),$.div("#row.row",$.div(t("player.configurator.software_version")),this._revision=$($.div("\xa0"))),$.div("#row.row",$.div(t("player.configurator.ip_address")),this._ip=$($.div("\xa0"))),this._ssid_row=$.div("#row.row",$.div(t("player.configurator.ssid")),this._ssid=$($.div("\xa0"))),$.div("#row.row.hidden",$.div(t("player.configurator.owner")),this._owner=$($.div("\xa0"))))}),this.updateView=function(t){this._serial.setText("\xa0"+t.box_serial),this._mcu_serial.setText("\xa0"+t.mcu_serial),this._revision.setText("\xa0"+t.revision),this._ip.setText("\xa0"+t.ip),t.ssid?this._ssid.setText("\xa0"+t.ssid):$(this._ssid_row).addClass("hidden"),this._owner.setText("speaker not claimed")}}"##,
        replacement: r##"Orthoplay.Player.Groups.Configurator.Info=function(e){this.configurator=e;this._maxVol=100;this._sLoud=null;this._sTp=null;var n=this;function fmtDsp(s){return!s||!s.total?"\xa0-":s.on===s.total?"\xa0on":0===s.on?"\xa0off":"\xa0on ("+s.on+"/"+s.total+")"}function applyDsp(d){d&&d.ok?(n._sLoud=d.loudness,n._sTp=d.trueplay,n._sonos_loud&&n._sonos_loud.setText(fmtDsp(d.loudness)),n._sonos_tp&&n._sonos_tp.setText(fmtDsp(d.trueplay))):(n._sonos_loud&&n._sonos_loud.setText("\xa0offline"),n._sonos_tp&&n._sonos_tp.setText("\xa0offline"))}this.refreshSonos=function(){var u=window.orthoplay_sonos&&window.orthoplay_sonos.getUrl();n._sonos_loud_row&&$(n._sonos_loud_row).applyClass("hidden",!u),n._sonos_tp_row&&$(n._sonos_tp_row).applyClass("hidden",!u),u&&window.orthoplay_sonos.getDsp(applyDsp)};this.html=$.makebuilder(function(){var el=$.div(".tbl.info.line-br_b",$.div("#row.row",$.div(t("player.configurator.serial_number")),this._serial=$($.div("\xa0"))),$.div("#row.row",$.div(t("player.configurator.mcu_serial_number")),this._mcu_serial=$($.div("\xa0"))),$.div("#row.row",$.div(t("player.configurator.software_version")),this._revision=$($.div("\xa0"))),$.div("#row.row",$.div(t("player.configurator.ip_address")),this._ip=$($.div("\xa0"))),this._ssid_row=$.div("#row.row",$.div(t("player.configurator.ssid")),this._ssid=$($.div("\xa0"))),$.div("#row.row",$.div("wifi quality"),this._wifi=$($.div("\xa0"))),$.div("#row.row",$.div("auto sleep"),this._sleep=$($.div(".link","\xa0"))),$.div("#row.row",$.div("max volume"),this._maxvol=$($.div(".link","\xa0100"))),$.div("#row.row",$.div("power"),this._standby=$($.div(".link","\xa0standby"))),this._sonos_loud_row=$.div("#row.row.sonos-row.hidden",$.div("sonos loudness"),this._sonos_loud=$($.div(".link","\xa0-"))),this._sonos_tp_row=$.div("#row.row.sonos-row.hidden",$.div("sonos trueplay"),this._sonos_tp=$($.div(".link","\xa0-"))));this._sleep.elm.onclick=function(ev){ev.stopPropagation();var sp=n.configurator.speaker;sp&&window.client&&client.speaker_set_sleep_enable(!sp.sleep_enable,sp.mac)};this._maxvol.elm.onclick=function(ev){ev.stopPropagation();var v=window.prompt("max volume (10-100):",String(n._maxVol));if(v!==null){var num=Math.max(10,Math.min(100,parseInt(v,10)||100));window.client&&client.group_set_max_volume(num)}};this._standby.elm.onclick=function(ev){ev.stopPropagation();if("function"!=typeof window.confirm||window.confirm("put OD-11 into standby?"))window.client&&client.group_enter_standby()};this._sonos_loud.elm.onclick=function(ev){ev.stopPropagation();var next=!(n._sLoud&&0<n._sLoud.on);n._sonos_loud.setText(next?"\xa0on":"\xa0off"),window.orthoplay_sonos&&window.orthoplay_sonos.setDsp("loudness",next,applyDsp)};this._sonos_tp.elm.onclick=function(ev){ev.stopPropagation();var next=!(n._sTp&&0<n._sTp.on);n._sonos_tp.setText(next?"\xa0on":"\xa0off"),window.orthoplay_sonos&&window.orthoplay_sonos.setDsp("trueplay",next,applyDsp)};$.subscribeEvent("maxVol",function(v){n._maxVol=v,n._maxvol&&n._maxvol.setText("\xa0"+v)});$.subscribeEvent("dev-telemetry",function(){n.configurator.speaker&&n.updateView(n.configurator.speaker)});$.subscribeEvent("sonos-bridge-changed",function(){n.refreshSonos()});return el}),this.updateView=function(t){this._serial.setText("\xa0"+t.box_serial),this._mcu_serial.setText("\xa0"+t.mcu_serial),this._revision.setText("\xa0"+t.revision+(t.dev_svn_rev?" ("+t.dev_svn_rev+")":"")),this._ip.setText("\xa0"+t.ip),t.ssid?this._ssid.setText("\xa0"+t.ssid):$(this._ssid_row).addClass("hidden"),this._wifi.setText("\xa0"+(t.wifi_quality!==undefined?t.wifi_quality+"%":"-")),this._sleep.setText("\xa0"+(t.sleep_enable===!1?"off":"on")),this._maxvol.setText("\xa0"+this._maxVol),this.refreshSonos()}}"##,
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
        rule: MatchRule::ExactOnce,
        target: r#"checkOnline:function(e){var t=(new Date).getTime(),i="onlineCb"+t;window[i]=function(t){e(t),delete window[i]};var s=document.getElementsByTagName("head")[0],n=$.script({src:"http://www.orthoplay.com/online.js?ref="+t});console.log(i,n),s.appendChild(n)},isLoggedIn:function(){return!(null===window.te_id||window.te_id===undefined)},login:function(t,e,i,s){AJAX.post("/login.json",{login:t,password:e},function(t,e){t?(window.te_id=e.email,Cookie.setValue("te_id",window.te_id),Raven.setUserContext({email:window.te_id}),i(e.email)):s(e.message)})},logout:function(){AJAX.get("/logout.json",function(e){e?(Cookie.clear(),clearLocationHash(),window.location=window.location.pathname="/"):toolbarAlert(t("server.error.failed_to_log_out"))})},checkLocation:function(){var t="/check.js";window.serverURL&&(t=window.serverURL+t),AJAX.get(t,function(t,e){if(t){var i=window.remote_ip!==e.remote_ip,s=window.speakers_list.length!==_.intersection(window.speakers_list,e.speakers);window.remote_ip=e.remote_ip,window.speakers_list=e.speakers,$.dispatchEvent("locationChange",i,s)}else $.dispatchEvent("noServerConnection")})},phoneGapRefreshSpeakerList:function(i){var t=window.serverURL+"/check.js";AJAX.get(t,function(t,e){t&&(window.remote_ip=e.remote_ip,window.speakers_list=e.speakers),i(t)})}"#,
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
        rule: MatchRule::ExactOnce,
        target: "this.orthoplay.connection_manager.bindEvent(\"speakerDiscoveryStart\",this,function(){n.background_scanning||(this.initial_time=Date.now(),setTimeout(_.bind(function(){this.found_fast||($.dispatchEvent(\"lobby-scanner\",\"scanning\"),$.dispatchEvent(\"lobby-showsubcontent\",Orthoplay.Lobby.Subcontent.Scanning))},this),600))}),this.orthoplay.connection_manager.bindEvent(\"speakerDiscoveryEnd\",this,function(t){if(n.background_scanning){if(!t)return;$.dispatchEvent(\"lobby-showdefaultsubcontent\",Orthoplay.Lobby.Subcontent.SpeakerFound)}var e=1200,i=3400,s=2800;if(this.found_fast=Date.now()-this.initial_time<500,this.has_ended_scan=!0,this.found_fast){if(Server.isLoggedIn()&&t)return void this.orthoplay.showPlayer();$.dispatchEvent(\"lobby-updatecontent\",\"speaker_found\"),$.dispatchEvent(\"lobby-showdefaultsubcontent\",Orthoplay.Lobby.Subcontent.SpeakerFound)}else t?(setTimeout(function(){$.dispatchEvent(\"lobby-updatecontent\",\"speaker_found\")},i),setTimeout(function(){$.dispatchEvent(\"lobby-scanner\",\"speaker_found\")},e),setTimeout(function(){$.dispatchEvent(\"lobby-showdefaultsubcontent\",Orthoplay.Lobby.Subcontent.SpeakerFound)},s)):(setTimeout(function(){$.dispatchEvent(\n\"lobby-updatecontent\",\"no_speaker_found\")},i),setTimeout(function(){$.dispatchEvent(\"lobby-scanner\",\"no_speaker_found\")},e),setTimeout(function(){$.dispatchEvent(\"lobby-showdefaultsubcontent\",Orthoplay.Lobby.Subcontent.NoSpeakerFound)},2*s))})",
        replacement: "this.orthoplay.connection_manager.bindEvent(\"speakerDiscoveryStart\",this,function(){n.background_scanning||(this.initial_time=Date.now(),this.found_fast=!1,this.has_ended_scan=!1,setTimeout(_.bind(function(){this.found_fast||this.has_ended_scan||n.connection_manager.isConnected()||($.dispatchEvent(\"lobby-scanner\",\"scanning\"),$.dispatchEvent(\"lobby-showsubcontent\",Orthoplay.Lobby.Subcontent.Scanning))},this),600))}),this.orthoplay.connection_manager.bindEvent(\"speakerDiscoveryEnd\",this,function(t){if(n.background_scanning){if(!t)return;$.dispatchEvent(\"lobby-showdefaultsubcontent\",Orthoplay.Lobby.Subcontent.SpeakerFound)}var e=400,i=700,s=600;if(this.found_fast=!!t&&Date.now()-this.initial_time<500,this.has_ended_scan=!0,this.found_fast){if(Server.isLoggedIn()&&t)return void this.orthoplay.showPlayer();$.dispatchEvent(\"lobby-updatecontent\",\"speaker_found\"),$.dispatchEvent(\"lobby-showdefaultsubcontent\",Orthoplay.Lobby.Subcontent.SpeakerFound)}else t?(setTimeout(function(){$.dispatchEvent(\"lobby-updatecontent\",\"speaker_found\")},i),setTimeout(function(){$.dispatchEvent(\"lobby-scanner\",\"speaker_found\")},e),setTimeout(function(){$.dispatchEvent(\"lobby-showdefaultsubcontent\",Orthoplay.Lobby.Subcontent.SpeakerFound)},s)):(setTimeout(function(){$.dispatchEvent(\"lobby-updatecontent\",\"no_speaker_found\")},i),setTimeout(function(){$.dispatchEvent(\"lobby-scanner\",\"no_speaker_found\")},e),setTimeout(function(){$.dispatchEvent(\"lobby-showdefaultsubcontent\",Orthoplay.Lobby.Subcontent.NoSpeakerFound)},2*s))}),this.orthoplay.connection_manager.bindEvent(\"speakerConnected\",this,function(){n.state===n.STATE_LOBBY&&($.dispatchEvent(\"lobby-updatecontent\",\"speaker_found\"),$.dispatchEvent(\"lobby-showdefaultsubcontent\",Orthoplay.Lobby.Subcontent.SpeakerFound))})",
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
        rule: MatchRule::ExactOnce,
        target: r#"Orthoplay.Lobby.First=function(i){var s=this;this.lobby=i,this.showScan=!1,this.html=$.makebuilder(function(){var e=$.div(".inline",$.br(),$.br(),this._install=$.div(".fold.l1.ed",$.p(".link",t("lobby.first.install"))),this._guides=$.div(".fold.l1.ed",$.p(".link",t("lobby.first.guides"))),this._logout=$.div(".fold.l1.ed",$.p(".link",t("lobby.first.log_out"))),this._login=$.div(".fold.l1.ed",$.p(".link",t("lobby.first.log_in"))),this._scan=$.div(".fold.l1.ed",$.p(".link",t("lobby.first.scan"))),this._loginForm=new Orthoplay.Lobby.First.Login(i));return this._install.onclick=function(t){t.stopPropagation(),s.lobby.showInstallScreen()},this._guides.onclick=function(t){t.stopPropagation(),window.open("https://teenageengineering.com/guides/od-11","_blank")},this._logout.onclick=function(t){t.stopPropagation(),Server.logout()},this._login.onclick=function(t){t.stopPropagation(),s.showLogin($(s._loginForm.__node__).hasClass("ed"))},this._scan.onclick=function(t){t.stopPropagation(),orthoplay.background_scanning=!1,orthoplay.connection_manager.is_scanning?($.dispatchEvent("lobby-scanner","scanning"),$.dispatchEvent("lobby-showsubcontent-image","NONE"),setTimeout(function(){$.dispatchEvent("lobby-showsubcontent",Orthoplay.Lobby.Subcontent.Scanning)},1e3)):orthoplay.connection_manager.scan()},$.subscribeEvent("lobby-updatecontent",_.bind(this.updateContent,this)),orthoplay.connection_manager.bindEvent("speakerConnected",this,function(){this.showScan=!1,this.updateContent()}),orthoplay.connection_manager.bindEvent("speakerDisconnected",this,function(){this.showScan=!0,this.updateContent()}),e}),this.showLogin=function(t){!0===t?(s._loginForm.willAppear(),$(s._loginForm.__node__).removeClass("ed")):$(s._loginForm.__node__).addClass("ed")},this.setVisible=Orthoplay.Lobby.buildSetVisible(),this.willAppear=function(){$.dispatchEvent("lobby-showdefaultsubcontent",null,{prio:99,resetprio:0}),this.showLogin(!1),this.updateContent()},this.willDisappear=function(){this.showLogin(!1),this.updateContent()},this.updateContent=function(t){orthoplay.connection_manager.isConnected()&&$.dispatchEvent("lobby-showdefaultsubcontent",Orthoplay.Lobby.Subcontent.SpeakerFound),$(this._install).removeClass("ed"),$(this._guides).removeClass("ed"),"no_speaker_found"==t&&(this.showScan=!0),$(this._scan).applyClass("ed",!this.showScan),$(this._login).addClass("ed"),$(this._loginForm.__node__).addClass("ed"),$(this._logout).addClass("ed")}}"#,
        replacement: r#"Orthoplay.Lobby.First=function(i){var s=this;this.lobby=i,this.showScan=!1,this.html=$.makebuilder(function(){var e=$.div(".inline",$.br(),$.br(),this._connect_ip=$.div(".fold.l1",$.p(".link","connect by ip")),this._install=$.div(".fold.l1.ed",$.p(".link",t("lobby.first.install"))),this._guides=$.div(".fold.l1.ed",$.p(".link",t("lobby.first.guides"))),this._scan=$.div(".fold.l1.ed",$.p(".link",t("lobby.first.scan"))));return this._connect_ip.onclick=function(t){t.stopPropagation(),orthoplay_connectIp()},this._install.onclick=function(t){t.stopPropagation(),s.lobby.showInstallScreen()},this._guides.onclick=function(t){t.stopPropagation(),window.open("https://teenageengineering.com/guides/od-11","_blank")},this._scan.onclick=function(t){t.stopPropagation(),orthoplay.background_scanning=!1,orthoplay.connection_manager.is_scanning?($.dispatchEvent("lobby-scanner","scanning"),$.dispatchEvent("lobby-showsubcontent-image","NONE"),setTimeout(function(){$.dispatchEvent("lobby-showsubcontent",Orthoplay.Lobby.Subcontent.Scanning)},1e3)):orthoplay.connection_manager.scan()},$.subscribeEvent("lobby-updatecontent",_.bind(this.updateContent,this)),orthoplay.connection_manager.bindEvent("speakerConnected",this,function(){this.showScan=!1,this.updateContent()}),orthoplay.connection_manager.bindEvent("speakerDisconnected",this,function(){this.showScan=!0,this.updateContent()}),e}),this.setVisible=Orthoplay.Lobby.buildSetVisible(),this.willAppear=function(){$.dispatchEvent("lobby-showdefaultsubcontent",null,{prio:99,resetprio:0}),this.updateContent()},this.willDisappear=function(){this.updateContent()},this.updateContent=function(t){orthoplay.connection_manager.isConnected()&&$.dispatchEvent("lobby-showdefaultsubcontent",Orthoplay.Lobby.Subcontent.SpeakerFound),$(this._install).removeClass("ed"),$(this._guides).removeClass("ed"),"no_speaker_found"==t&&(this.showScan=!0),$(this._scan).applyClass("ed",!this.showScan)}}"#,
    },
    Patch {
        id: "boot_url_search_params_ip",
        rationale: "strip dead ios app banner, parse ?ip= & ?sonos= params, wire sonos sync helper, reconnect on pwa resume",
        rule: MatchRule::ExactOnce,
        target: "window.orthoplay=new Orthoplay,isIOS()&&addSmartAppBanner(),$(t).prependChild(orthoplay);var e=window.location.search.match(/ip=(.*)&?/);e&&(orthoplay.connection_manager.disabled=!0,orthoplay.connection_manager.connect(new OD11(e[1],orthoplay.connection_manager))),",
        replacement: r#"window.orthoplay=new Orthoplay,$(t).prependChild(orthoplay);var spm=new URLSearchParams(window.location.search),sb=spm.get("sonos");sb&&orthoplay_sonos.setUrl(sb);var e=spm.get("ip");e&&(e=e.trim(),orthoplay_ls("orthoplay_last_ip",e),orthoplay.connection_manager.disabled=!0,orthoplay.connection_manager.connect(new OD11(e,orthoplay.connection_manager))),document.addEventListener("visibilitychange",function(){!document.hidden&&window.orthoplay&&orthoplay.connection_manager&&!orthoplay.connection_manager.isConnected()&&(orthoplay.connection_manager.disabled=!1,orthoplay.connection_manager.scan())}),"#,
    },
];

pub const CSS_PATCHES: &[Patch] = &[
    // full-width fit-height deck (5/6) + transport (1/6 + 2px overscan so #ccc groups never peek 1px at bottom)
    Patch {
        id: "css_toolbar_status_squares_and_fit_view",
        rationale: "style top-right mute/spotify squares, full-width fit-height layout, ios wheel touch-action, pwa safe areas",
        rule: MatchRule::ExactOnce,
        target: "div.orthoheader div.orthobar .tool-link .tool-icon svg #rect1,div.orthoheader div.orthobar .tool-link .tool-icon svg #rect2{fill:#7f7f7f}",
        replacement: "div.orthoheader div.orthobar .tool-link .tool-icon svg #rect1,div.orthoheader div.orthobar .tool-link .tool-icon svg #rect2{fill:#7f7f7f}div.orthoheader div.orthobar .view-link{z-index:9960;position:relative;float:right;cursor:pointer;height:100%;padding-left:16px;box-sizing:border-box;touch-action:manipulation}div.orthoheader div.orthobar .view-link .view-text{float:right;margin-right:-0.35em;color:#cccccc;opacity:0;transition:opacity 0.4s}.no-touch div.orthoheader div.orthobar .view-link:hover .view-text{opacity:1}div.orthoheader div.orthobar .view-link .view-icon{width:3.5em;float:right}div.orthoheader div.orthobar .view-link .view-icon svg{right:0;width:100%;height:100%}div.orthoheader div.orthobar .view-link .view-icon svg #rect1,div.orthoheader div.orthobar .view-link .view-icon svg #rect2{fill:#7f7f7f;transition:fill 0.25s}div.orthoheader div.orthobar .view-link .view-icon.muted svg #rect1{fill:#e53935}div.orthoheader div.orthobar .view-link .view-icon.spotify svg #rect2{fill:#1db954}div.orthoheader div.orthobar .view-link .view-icon.sync svg #rect2{fill:#ff5000}div.configurator div.info div.row.sonos-row,div.configurator div.info div.row.sonos-row .link{color:#ff5000}@media (max-width: 800px){div.orthoheader div.orthobar .view-link{min-width:116px;padding-left:44px}}div.player div.drawer div.contents.in{opacity:0;visibility:hidden;pointer-events:none}@media (min-width: 801px){body.fit-view{--deck-h:min(55.556vw, calc((100dvh - var(--bar-h, 50px)) * 5 / 6));--tr-h:min(11.111vw, calc((100dvh - var(--bar-h, 50px)) / 6 + 2px))}body.fit-view div.player .area-orthoremote{height:var(--deck-h)}body.fit-view div.player .area-orthoremote .player-volume,body.fit-view div.player .area-widgets .inputsource .current-source,body.fit-view div.player .area-widgets .inputsource .current-source>div,body.fit-view div.player .area-widgets .colorwheel .icon,body.fit-view div.player .area-transport .transport{height:100%}body.fit-view div.player .area-orthoremote .svgwrap,body.fit-view div.player .area-widgets div.button .svgwrap,body.fit-view div.player .area-transport .transport-wrap{padding-top:0;height:100%}body.fit-view div.player .area-widgets{display:grid;grid-template-columns:repeat(4,1fr);grid-template-rows:2fr 2fr 1fr;height:var(--deck-h);position:relative;overflow:hidden}body.fit-view div.player .area-widgets>div:last-child{display:contents}body.fit-view div.player .area-widgets>div.play{grid-column:1/3;grid-row:1;width:100%;height:100%;float:none}body.fit-view div.player .area-widgets>div.inputsource{grid-column:3/5;grid-row:1;width:100%;height:100%;float:none}body.fit-view div.player .area-widgets>div.prev{grid-column:1/3;grid-row:2;width:100%;height:100%;float:none}body.fit-view div.player .area-widgets>div.next{grid-column:3/5;grid-row:2;width:100%;height:100%;float:none}body.fit-view div.player .area-widgets>div.colorwheel{grid-column:1;grid-row:3;width:100%;height:100%;float:none}body.fit-view div.player .area-widgets div.equalizer{grid-row:3;width:100%;height:100%;float:none}body.fit-view div.player .area-widgets>div.drawer{position:absolute;top:40%;left:0;right:0;height:0;float:none}body.fit-view div.player .area-widgets div.drawer div.button{height:calc(var(--deck-h) * 0.2)}body.fit-view div.player .area-transport{height:var(--tr-h);overflow:hidden}body.fit-view div.player .area-transport .transport-wrap div.transport svg{transform:none}}div.player .area-orthoremote svg #wheel{touch-action:none}div.player div.player-volume .passthrough{pointer-events:none}div.player .area-orthoremote svg #vol-hit,div.player .area-orthoremote svg #sync-hit{cursor:pointer;touch-action:manipulation}div.player .area-orthoremote svg #sync-btn{fill:#000;pointer-events:none;user-select:none;transition:fill 0.25s}div.player .area-orthoremote svg #sync-btn.synced{fill:#ff5000}div.player .menu-spacer{margin-top:env(safe-area-inset-top, 0px)}div.lobby{padding-top:env(safe-area-inset-top, 0px)}.win div.lobby-container div.sub{pointer-events:none}.win div.lobby-container div.sub .clickable,.win div.lobby-container div.sub .link,.win div.lobby-container div.sub a,.win div.lobby-container div.sub input,.win div.lobby-container div.sub form{pointer-events:auto}.win div.lobby-container div.sub-images .out{pointer-events:none}body{padding-bottom:env(safe-area-inset-bottom, 0px)}.clickable,.link{-webkit-tap-highlight-color:transparent}",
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
