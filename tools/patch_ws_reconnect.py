#!/usr/bin/env python3
"""Idempotent patcher that installs the Krunk browser WebSocket reconnect supervisor.

Why here (worker JS, not KrunkRust and not kr_app_bg-*.wasm):
  - KrunkRust's wasm32 output (3,071,162 B) is not the 22,238,225 B browser wasm
    (pkg-gl/kr_app_bg-7257fffe446c.wasm), and kr-net disables native WebSockets on
    wasm32.
  - Inside kr_app_bg-*.wasm, both Rust kr_net::socket::web and embedded Luau
    io-client.js (0x129c5a5..0x129f2a0) route every game WebSocket frame and
    CloseEvent through globalThis.WebSocket inside the worker.
  - Wrapping globalThis.WebSocket and globalThis.fetch in the worker right after
    netguard-*.js leaves kr_app_bg-*.wasm untouched, so it composes with zero
    conflicts alongside the melee seat's 15 nil-guard patches
    (dfc2fe77a4e4d907ea0debce427b7360fb1110e3bea92f314de08ef04b7c5ed0).

What the supervisor does:
  - Captures the latest /seek-game URL, gameId, region, and outgoing C2S ["en", ...]
    loadout frame.
  - On transient closes (1012 "server restart", 1006, 1001, 1011, 1013, and 1000
    without a rejection reason) or transport errors: suppresses the CloseEvent so
    the client never tears down the match or shows "Lost Connection", waits with
    bounded exponential backoff (base 2000 ms, max 15000 ms, max 4 attempts),
    re-calls /seek-game with autoChangeGame=false and the same gameId to obtain a
    fresh 30s clientId JWT, opens a new WebSocket, waits for io-init, re-sends the
    captured ["en", ...] loadout frame, and flips resync=1 on the first post-
    reconnect C2S ["q", ...] frame.
  - On any server-side rejection (banned, kicked, inactivity, room full, game full,
    invalid token, unauthorized, forbidden, version mismatch, wrong/bad password,
    server rejected, access denied, maintenance) or after 4 failed attempts:
    forwards the real CloseEvent so the modal displays and stops retrying.
  - On explicit ws.close() by the client: never reconnects.

Usage:
  python3 tools/patch_ws_reconnect.py --target dist/worker-3c98ed9a22bf.js [--dry-run]
  python3 tools/patch_ws_reconnect.py --target dist/worker-3c98ed9a22bf.js --revert
"""

from __future__ import annotations

import argparse
import datetime
import hashlib
import os
import re
import shutil
import sys
import tempfile
from pathlib import Path

MARKER = "/*__KRUNK_WS_RECONNECT_V1__*/"
END_MARKER = "/*__END_KRUNK_WS_RECONNECT_V1__*/"

SUPERVISOR_JS = r"""/*__KRUNK_WS_RECONNECT_V1__*/(function(){
if(globalThis.__krWsReconnect)return;
const RECONNECT_BASE_DELAY_MS=2000;
const RECONNECT_MAX_DELAY_MS=15000;
const RECONNECT_MAX_ATTEMPTS=4;
const AHNUM_STEP=0x02;
const REJECTION_PATTERNS=['banned','kicked','inactivity','room full','game full','invalid token','unauthorized','forbidden','version mismatch','wrong password','bad password','server rejected','access denied','maintenance'];
const TRANSIENT_CODES=new Set([1000,1001,1006,1011,1012,1013]);
const TRANSIENT_PATTERNS=['server restart','service restart','going away','try again later','abnormal','connection reset','connection refused','broken pipe','unexpected eof','connection aborted','timed out','eof','websocket closed','connection closed','network is unreachable','bad gateway','service unavailable','502','503','504'];
function isRejectedText(text){
  const low=String(text||'').toLowerCase();
  for(let i=0;i<REJECTION_PATTERNS.length;i++){
    if(low.indexOf(REJECTION_PATTERNS[i])!==-1)return true;
  }
  return false;
}
function isTransientClose(code,reason){
  const r=String(reason||'');
  if(isRejectedText(r))return false;
  if(TRANSIENT_CODES.has(code))return true;
  const low=r.toLowerCase();
  for(let i=0;i<TRANSIENT_PATTERNS.length;i++){
    if(low.indexOf(TRANSIENT_PATTERNS[i])!==-1)return true;
  }
  return false;
}
function backoffDelayMs(attempt){
  return Math.min(RECONNECT_MAX_DELAY_MS,RECONNECT_BASE_DELAY_MS*Math.pow(2,Math.max(0,attempt-1)));
}
function isGameSocketUrl(url){
  try{
    const base=(globalThis.location&&!/^blob:/.test(globalThis.location.href)&&globalThis.location.href)||globalThis.__krBase||'https://rust.krunk.io/';
    const u=new URL(String(url),base);
    if(u.protocol!=='ws:'&&u.protocol!=='wss:')return false;
    return u.pathname==='/ws'||u.pathname.endsWith('/ws');
  }catch(e){return false;}
}
function toBytes(data){
  if(data instanceof ArrayBuffer)return new Uint8Array(data);
  if(ArrayBuffer.isView(data))return new Uint8Array(data.buffer,data.byteOffset,data.byteLength);
  return null;
}
function parseMsgpackTag(bytes){
  if(!bytes||bytes.length<3)return null;
  let off=0;
  const b0=bytes[0];
  let len=0;
  if((b0&0xf0)===0x90){len=b0&0x0f;off=1;}
  else if(b0===0xdc&&bytes.length>=5){len=(bytes[1]<<8)|bytes[2];off=3;}
  else return null;
  if(len<1||off>=bytes.length)return null;
  const t0=bytes[off];
  let slen=0,soff=off+1;
  if((t0&0xe0)===0xa0){slen=t0&0x1f;}
  else if(t0===0xd9&&off+1<bytes.length){slen=bytes[off+1];soff=off+2;}
  else return null;
  if(soff+slen>bytes.length)return null;
  let tag='';
  for(let i=0;i<slen;i++)tag+=String.fromCharCode(bytes[soff+i]);
  return {tag,afterTag:soff+slen,len};
}
function readMsgpackStr(bytes,off){
  if(!bytes||off>=bytes.length)return null;
  const b=bytes[off];
  let slen=0,soff=off+1;
  if((b&0xe0)===0xa0){slen=b&0x1f;}
  else if(b===0xd9&&off+1<bytes.length){slen=bytes[off+1];soff=off+2;}
  else return null;
  if(soff+slen>bytes.length)return null;
  let s='';
  for(let i=0;i<slen;i++)s+=String.fromCharCode(bytes[soff+i]);
  return s;
}
function withAhTrailer(payload,ahNum){
  const out=new Uint8Array(payload.length+2);
  out.set(payload,0);
  out[payload.length]=(ahNum>>4)&0x0f;
  out[payload.length+1]=ahNum&0x0f;
  return out;
}
function msgpackSkip(bytes,off,depth){
  if(depth>64||off>=bytes.length)return -1;
  const b=bytes[off++];
  if(b<=0x7f||b>=0xe0)return off;
  if((b&0xe0)===0xa0){const n=b&0x1f;return off+n<=bytes.length?off+n:-1;}
  if((b&0xf0)===0x90){let c=b&0x0f;while(c-->0){off=msgpackSkip(bytes,off,depth+1);if(off<0)return -1;}return off;}
  if((b&0xf0)===0x80){let c=(b&0x0f)*2;while(c-->0){off=msgpackSkip(bytes,off,depth+1);if(off<0)return -1;}return off;}
  if(b===0xc0||b===0xc2||b===0xc3)return off;
  if(b===0xcc||b===0xd0)return off+1<=bytes.length?off+1:-1;
  if(b===0xcd||b===0xd1)return off+2<=bytes.length?off+2:-1;
  if(b===0xca||b===0xce||b===0xd2)return off+4<=bytes.length?off+4:-1;
  if(b===0xcb||b===0xcf||b===0xd3)return off+8<=bytes.length?off+8:-1;
  if(b===0xc4||b===0xd9){if(off>=bytes.length)return -1;const n=bytes[off++];return off+n<=bytes.length?off+n:-1;}
  if(b===0xc5||b===0xda){if(off+2>bytes.length)return -1;const n=(bytes[off]<<8)|bytes[off+1];off+=2;return off+n<=bytes.length?off+n:-1;}
  if(b===0xc6||b===0xdb){if(off+4>bytes.length)return -1;const n=((bytes[off]<<24)|(bytes[off+1]<<16)|(bytes[off+2]<<8)|bytes[off+3])>>>0;off+=4;return off+n<=bytes.length?off+n:-1;}
  if(b===0xdc){if(off+2>bytes.length)return -1;let c=(bytes[off]<<8)|bytes[off+1];off+=2;while(c-->0){off=msgpackSkip(bytes,off,depth+1);if(off<0)return -1;}return off;}
  if(b===0xdd){if(off+4>bytes.length)return -1;let c=((bytes[off]<<24)|(bytes[off+1]<<16)|(bytes[off+2]<<8)|bytes[off+3])>>>0;off+=4;while(c-->0){off=msgpackSkip(bytes,off,depth+1);if(off<0)return -1;}return off;}
  if(b===0xde){if(off+2>bytes.length)return -1;let c=((bytes[off]<<8)|bytes[off+1])*2;off+=2;while(c-->0){off=msgpackSkip(bytes,off,depth+1);if(off<0)return -1;}return off;}
  if(b===0xdf){if(off+4>bytes.length)return -1;let c=(((bytes[off]<<24)|(bytes[off+1]<<16)|(bytes[off+2]<<8)|bytes[off+3])>>>0)*2;off+=4;while(c-->0){off=msgpackSkip(bytes,off,depth+1);if(off<0)return -1;}return off;}
  if(b===0xd4)return off+2<=bytes.length?off+2:-1;
  if(b===0xd5)return off+3<=bytes.length?off+3:-1;
  if(b===0xd6)return off+5<=bytes.length?off+5:-1;
  if(b===0xd7)return off+9<=bytes.length?off+9:-1;
  if(b===0xd8)return off+17<=bytes.length?off+17:-1;
  if(b===0xc7){if(off+2>bytes.length)return -1;const n=bytes[off]+1;off++;return off+n<=bytes.length?off+n:-1;}
  if(b===0xc8){if(off+3>bytes.length)return -1;const n=((bytes[off]<<8)|bytes[off+1])+1;off+=2;return off+n<=bytes.length?off+n:-1;}
  if(b===0xc9){if(off+5>bytes.length)return -1;const n=(((bytes[off]<<24)|(bytes[off+1]<<16)|(bytes[off+2]<<8)|bytes[off+3])>>>0)+1;off+=4;return off+n<=bytes.length?off+n:-1;}
  return -1;
}
function stripAhTrailer(bytes){
  if(!bytes||bytes.length<3)return bytes;
  const end=msgpackSkip(bytes,0,0);
  if(end===bytes.length-2){
    const hi=bytes[bytes.length-2],lo=bytes[bytes.length-1];
    if(hi<=0x0f&&lo<=0x0f)return bytes.slice(0,end);
  }
  return bytes;
}
function patchQResync(bytes){
  const info=parseMsgpackTag(bytes);
  if(!info||info.tag!=='q'||info.afterTag>=bytes.length)return {bytes,patched:false};
  const copy=bytes.slice();
  const rByte=copy[info.afterTag];
  if(rByte===0x00){copy[info.afterTag]=0x01;return {bytes:copy,patched:true};}
  if(rByte===0xc2){copy[info.afterTag]=0xc3;return {bytes:copy,patched:true};}
  if(rByte===0x01||rByte===0xc3){return {bytes:copy,patched:true};}
  return {bytes:copy,patched:false};
}
const state={
  version:'1.0.0',
  lastSeekUrl:null,
  lastSeekMeta:null,
  active:null,
  lastClose:null,
  stats:{reconnectsStarted:0,reconnectsSucceeded:0,reconnectsFailed:0,rejectionsForwarded:0,resyncFramesSent:0,enterFramesReplayed:0,transientClosesSuppressed:0},
  constants:{RECONNECT_BASE_DELAY_MS,RECONNECT_MAX_DELAY_MS,RECONNECT_MAX_ATTEMPTS,REJECTION_PATTERNS,TRANSIENT_PATTERNS,TRANSIENT_CODES:Array.from(TRANSIENT_CODES)},
  classifyClose:isTransientClose,
  isRejectedText,
  backoffDelayMs,
  isGameSocketUrl,
  stripAhTrailer
};
globalThis.__krWsReconnect=state;
const origFetch=globalThis.fetch;
if(typeof origFetch==='function'){
  globalThis.fetch=function(input,init){
    try{
      const url=typeof input==='string'?input:(input&&input.url)||'';
      if(typeof url==='string'&&url.indexOf('/seek-game')!==-1){
        state.lastSeekUrl=url;
      }
    }catch(e){}
    return origFetch.call(this,input,init);
  };
}
const OrigWS=globalThis.WebSocket;
if(typeof OrigWS!=='function')return;
function makeCloseEvent(code,reason,wasClean){
  try{
    if(typeof CloseEvent==='function')return new CloseEvent('close',{code:code||1006,reason:String(reason||''),wasClean:!!wasClean});
  }catch(e){}
  return {type:'close',code:code||1006,reason:String(reason||''),wasClean:!!wasClean};
}
class SupervisedGameSocket{
  constructor(url,protocols){
    this._url=String(url);
    this._protocols=protocols;
    this._binaryType='blob';
    this._userClosed=false;
    this._reconnecting=false;
    this._attempt=0;
    this._timer=null;
    this._lastEnterPayload=null;
    this._roomId=null;
    this._socketId=null;
    this._ahNum=0;
    this._ahMismatch=false;
    this._resyncNextQ=false;
    this._awaitingRejoinInit=false;
    this._pendingSend=[];
    this._listeners={open:new Set(),message:new Set(),close:new Set(),error:new Set()};
    this._onopen=null;
    this._onmessage=null;
    this._onclose=null;
    this._onerror=null;
    try{
      const u=new URL(this._url);
      this._roomId=u.searchParams.get('gameId')||u.searchParams.get('game')||null;
    }catch(e){}
    state.active=this;
    this._attachSocket(this._openRaw(this._url));
  }
  _openRaw(url){
    return this._protocols!==undefined?new OrigWS(url,this._protocols):new OrigWS(url);
  }
  _emit(type,ev){
    const prop=this['_on'+type];
    if(typeof prop==='function'){try{prop.call(this,ev);}catch(e){console.error('[kr-reconnect] handler error',type,e);}}
    const set=this._listeners[type];
    if(set){for(const fn of Array.from(set)){try{fn.call(this,ev);}catch(e){console.error('[kr-reconnect] listener error',type,e);}}}
  }
  _sendRaw(data){
    if(!this._ws||this._ws.readyState!==OrigWS.OPEN)return false;
    this._ws.send(data);
    return true;
  }
  _attachSocket(ws){
    this._ws=ws;
    ws.binaryType=this._binaryType;
    ws.onopen=(ev)=>{
      if(ws!==this._ws)return;
      if(this._reconnecting){
        this._awaitingRejoinInit=true;
        this._ahNum=0;
        console.info('[kr-reconnect] socket reopened attempt='+this._attempt+' room='+String(this._roomId||'unknown'));
      }else{
        this._emit('open',ev);
      }
    };
    ws.onmessage=(ev)=>{
      if(ws!==this._ws)return;
      const bytes=toBytes(ev&&ev.data);
      if(bytes){
        const info=parseMsgpackTag(bytes);
        if(info){
          if(info.tag==='io-init'){
            const sid=readMsgpackStr(bytes,info.afterTag);
            if(sid)this._socketId=sid;
            if(this._reconnecting&&this._awaitingRejoinInit){
              this._awaitingRejoinInit=false;
              if(this._lastEnterPayload){
                const frame=withAhTrailer(this._lastEnterPayload,this._ahNum);
                this._ahNum=(this._ahNum+AHNUM_STEP)&0xff;
                this._sendRaw(frame);
                state.stats.enterFramesReplayed++;
                console.info('[kr-reconnect] replayed en loadout room='+String(this._roomId||'unknown')+' socketId='+String(this._socketId||''));
              }
              this._resyncNextQ=true;
              this._ahMismatch=true;
              this._reconnecting=false;
              this._attempt=0;
              state.stats.reconnectsSucceeded++;
              const queued=this._pendingSend;
              this._pendingSend=[];
              for(const qf of queued){try{this.send(qf);}catch(e){}}
              console.info('[kr-reconnect] rejoined room='+String(this._roomId||'unknown')+' socketId='+String(this._socketId||'')+' resync=true');
            }
          }else if(info.tag==='inst-id'){
            const rid=readMsgpackStr(bytes,info.afterTag);
            if(rid)this._roomId=rid;
          }
        }
      }
      this._emit('message',ev);
    };
    ws.onerror=(ev)=>{
      if(ws!==this._ws)return;
      if(this._reconnecting){
        console.info('[kr-reconnect] suppressed error during reconnect');
        return;
      }
      this._emit('error',ev);
    };
    ws.onclose=(ev)=>{
      if(ws!==this._ws)return;
      const code=ev&&typeof ev.code==='number'?ev.code:1006;
      const reason=ev&&typeof ev.reason==='string'?ev.reason:'';
      const wasClean=!!(ev&&ev.wasClean);
      state.lastClose={code,reason,wasClean,roomId:this._roomId,ts:Date.now()};
      if(this._userClosed){
        this._emit('close',ev||makeCloseEvent(code,reason,wasClean));
        return;
      }
      if(!isTransientClose(code,reason)){
        state.stats.rejectionsForwarded++;
        console.info('[kr-reconnect] terminal close code='+code+' reason='+JSON.stringify(reason)+' forwarding modal');
        this._emit('close',ev||makeCloseEvent(code,reason,wasClean));
        return;
      }
      state.stats.transientClosesSuppressed++;
      if(this._attempt>=RECONNECT_MAX_ATTEMPTS){
        state.stats.reconnectsFailed++;
        console.info('[kr-reconnect] max attempts ('+RECONNECT_MAX_ATTEMPTS+') exhausted code='+code+' forwarding modal');
        this._emit('close',ev||makeCloseEvent(code,reason,wasClean));
        return;
      }
      this._reconnecting=true;
      if(this._attempt===0)state.stats.reconnectsStarted++;
      this._attempt++;
      const delay=backoffDelayMs(this._attempt);
      console.info('[kr-reconnect] transient close code='+code+' reason='+JSON.stringify(reason)+' attempt='+this._attempt+'/'+RECONNECT_MAX_ATTEMPTS+' delay='+delay+'ms room='+String(this._roomId||'unknown'));
      clearTimeout(this._timer);
      this._timer=setTimeout(()=>{this._tryReconnect(code,reason,wasClean);},delay);
    };
  }
  async _resolveReconnectUrl(){
    const seek=state.lastSeekUrl;
    if(!seek||!this._roomId)return {url:this._url,rejected:false,reason:''};
    try{
      const base=(globalThis.location&&!/^blob:/.test(globalThis.location.href)&&globalThis.location.href)||globalThis.__krBase||'https://rust.krunk.io/';
      const su=new URL(seek,base);
      su.searchParams.set('game',this._roomId);
      su.searchParams.set('autoChangeGame','false');
      const res=await origFetch.call(globalThis,su.toString());
      if(!res.ok){
        const msg='seek-game HTTP '+res.status;
        if(res.status>=400&&res.status<500&&res.status!==429)return {url:null,rejected:true,reason:msg};
        return {url:null,rejected:false,reason:msg};
      }
      const data=await res.json();
      if(data&&(data.error||data.changeReason)){
        const msg=String(data.error||data.changeReason||'server rejected');
        return {url:null,rejected:true,reason:msg};
      }
      if(data&&data.host&&data.clientId&&data.gameId){
        const proto=this._url.startsWith('ws://')?'ws://':'wss://';
        const next=proto+data.host+'/ws?gameId='+encodeURIComponent(data.gameId)+'&clientKey='+encodeURIComponent(data.clientId);
        return {url:next,rejected:false,reason:''};
      }
      return {url:this._url,rejected:false,reason:''};
    }catch(e){
      return {url:null,rejected:false,reason:String(e&&e.message||e)};
    }
  }
  async _tryReconnect(origCode,origReason,origWasClean){
    if(this._userClosed)return;
    const resolved=await this._resolveReconnectUrl();
    if(this._userClosed)return;
    if(resolved.rejected){
      state.stats.rejectionsForwarded++;
      state.stats.reconnectsFailed++;
      this._reconnecting=false;
      console.info('[kr-reconnect] seek-game rejected reason='+JSON.stringify(resolved.reason)+' forwarding modal');
      this._emit('close',makeCloseEvent(origCode,resolved.reason,origWasClean));
      return;
    }
    if(!resolved.url){
      if(this._attempt>=RECONNECT_MAX_ATTEMPTS){
        state.stats.reconnectsFailed++;
        this._reconnecting=false;
        console.info('[kr-reconnect] max attempts ('+RECONNECT_MAX_ATTEMPTS+') exhausted after seek failure');
        this._emit('close',makeCloseEvent(origCode,resolved.reason||origReason,origWasClean));
        return;
      }
      this._attempt++;
      const delay=backoffDelayMs(this._attempt);
      console.info('[kr-reconnect] seek-game transient error='+JSON.stringify(resolved.reason)+' attempt='+this._attempt+'/'+RECONNECT_MAX_ATTEMPTS+' delay='+delay+'ms');
      clearTimeout(this._timer);
      this._timer=setTimeout(()=>{this._tryReconnect(origCode,origReason,origWasClean);},delay);
      return;
    }
    this._url=resolved.url;
    try{
      this._attachSocket(this._openRaw(this._url));
    }catch(e){
      if(this._attempt>=RECONNECT_MAX_ATTEMPTS){
        state.stats.reconnectsFailed++;
        this._reconnecting=false;
        this._emit('close',makeCloseEvent(1006,String(e&&e.message||e),false));
        return;
      }
      this._attempt++;
      const delay=backoffDelayMs(this._attempt);
      clearTimeout(this._timer);
      this._timer=setTimeout(()=>{this._tryReconnect(1006,String(e&&e.message||e),false);},delay);
    }
  }
  send(data){
    let out=data;
    const bytes=toBytes(data);
    if(bytes){
      const info=parseMsgpackTag(bytes);
      if(info&&info.tag==='en'){
        this._lastEnterPayload=stripAhTrailer(bytes);
      }
      if(this._reconnecting){
        if(this._pendingSend.length<32)this._pendingSend.push(data);
        return;
      }
      if(info&&info.tag==='q'&&this._resyncNextQ){
        const p=patchQResync(bytes);
        if(p.patched){
          this._resyncNextQ=false;
          state.stats.resyncFramesSent++;
          out=p.bytes;
          console.info('[kr-reconnect] marked resync=1 on first post-reconnect q frame');
        }
      }
      if(this._ahMismatch&&info&&info.tag!=='cptR'){
        const payload=stripAhTrailer(toBytes(out)||bytes);
        out=withAhTrailer(payload,this._ahNum);
        this._ahNum=(this._ahNum+AHNUM_STEP)&0xff;
      }
    }else if(this._reconnecting){
      return;
    }
    return this._sendRaw(out);
  }
  close(code,reason){
    this._userClosed=true;
    this._reconnecting=false;
    clearTimeout(this._timer);
    if(this._ws){
      if(code!==undefined&&reason!==undefined)return this._ws.close(code,reason);
      if(code!==undefined)return this._ws.close(code);
      return this._ws.close();
    }
  }
  addEventListener(type,fn){if(this._listeners[type]&&typeof fn==='function')this._listeners[type].add(fn);}
  removeEventListener(type,fn){if(this._listeners[type])this._listeners[type].delete(fn);}
  dispatchEvent(ev){if(ev&&ev.type)this._emit(ev.type,ev);return true;}
  get binaryType(){return this._binaryType;}
  set binaryType(v){this._binaryType=v;if(this._ws)this._ws.binaryType=v;}
  get readyState(){if(this._reconnecting)return OrigWS.OPEN;return this._ws?this._ws.readyState:OrigWS.CLOSED;}
  get url(){return this._url;}
  get protocol(){return this._ws?this._ws.protocol:'';}
  get extensions(){return this._ws?this._ws.extensions:'';}
  get bufferedAmount(){return this._ws?this._ws.bufferedAmount:0;}
  get onopen(){return this._onopen;}
  set onopen(v){this._onopen=v;}
  get onmessage(){return this._onmessage;}
  set onmessage(v){this._onmessage=v;}
  get onclose(){return this._onclose;}
  set onclose(v){this._onclose=v;}
  get onerror(){return this._onerror;}
  set onerror(v){this._onerror=v;}
}
function WrappedWebSocket(url,protocols){
  if(isGameSocketUrl(url))return new SupervisedGameSocket(url,protocols);
  return protocols!==undefined?new OrigWS(url,protocols):new OrigWS(url);
}
WrappedWebSocket.prototype=OrigWS.prototype;
Object.assign(WrappedWebSocket,{CONNECTING:OrigWS.CONNECTING,OPEN:OrigWS.OPEN,CLOSING:OrigWS.CLOSING,CLOSED:OrigWS.CLOSED});
globalThis.WebSocket=WrappedWebSocket;
})();/*__END_KRUNK_WS_RECONNECT_V1__*/"""


def sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def atomic_write(path: Path, data: bytes) -> None:
    fd, tmp_name = tempfile.mkstemp(prefix=path.name + ".tmp-", dir=str(path.parent))
    try:
        with os.fdopen(fd, "wb") as f:
            f.write(data)
            f.flush()
            os.fsync(f.fileno())
        mode = (path.stat().st_mode & 0o777) if path.exists() else 0o644
        os.chmod(tmp_name, mode)
        os.replace(tmp_name, path)
    except Exception:
        try:
            os.unlink(tmp_name)
        except OSError:
            pass
        raise


def find_injection_point(text: str) -> int:
    # Inject immediately after the netguard module import so URL rewriting runs first.
    m = re.search(r"import\s*['\"]\.\/netguard-[^'\"]+['\"]\s*;", text)
    if m:
        return m.end()
    m = re.search(r"import\s*['\"]\.\/netpolicy-[^'\"]+['\"]\s*;", text)
    if m:
        return m.end()
    return 0


def main() -> int:
    ap = argparse.ArgumentParser(description="Install or revert WebSocket reconnect supervisor in a worker JS file.")
    ap.add_argument("--target", required=True, help="Path to worker-*.js file to patch")
    ap.add_argument("--dry-run", action="store_true", help="Report planned change without writing")
    ap.add_argument("--revert", action="store_true", help="Strip the injected supervisor block cleanly")
    ap.add_argument("--out", help="Optional output path (defaults to in-place atomic replace)")
    args = ap.parse_args()

    target = Path(args.target)
    if not target.is_file():
        print(f"error: target not found: {target}", file=sys.stderr)
        return 1

    orig = target.read_text("utf-8")
    orig_bytes = orig.encode("utf-8")
    orig_sha = sha256_bytes(orig_bytes)

    if args.revert:
        if MARKER not in orig:
            print(f"noop: {target} does not contain {MARKER} (sha256={orig_sha}, bytes={len(orig_bytes)})")
            return 0
        start = orig.index(MARKER)
        end = orig.index(END_MARKER, start) + len(END_MARKER)
        new_text = orig[:start] + orig[end:]
        new_bytes = new_text.encode("utf-8")
        new_sha = sha256_bytes(new_bytes)
        if args.dry_run:
            print(f"dry-run revert: {target} {len(orig_bytes)} -> {len(new_bytes)} B, sha256 {orig_sha[:12]} -> {new_sha[:12]}")
            return 0
        out_path = Path(args.out) if args.out else target
        if not args.out:
            ts = datetime.datetime.now(datetime.timezone.utc).strftime("%Y%m%dT%H%M%SZ")
            bak = target.with_name(f"{target.name}.bak-{ts}")
            shutil.copy2(target, bak)
            print(f"backup: {bak}")
        atomic_write(out_path, new_bytes)
        print(f"reverted: {out_path} ({len(new_bytes)} B, sha256={new_sha})")
        return 0

    if MARKER in orig:
        print(f"noop: {target} already patched with {MARKER} (sha256={orig_sha}, bytes={len(orig_bytes)})")
        return 0

    pos = find_injection_point(orig)
    new_text = orig[:pos] + SUPERVISOR_JS + orig[pos:]
    new_bytes = new_text.encode("utf-8")
    new_sha = sha256_bytes(new_bytes)
    short_hash = new_sha[:12]

    if args.dry_run:
        print(
            f"dry-run patch: {target} inject@{pos} "
            f"{len(orig_bytes)} -> {len(new_bytes)} B (+{len(new_bytes) - len(orig_bytes)} B), "
            f"sha256 {orig_sha[:12]} -> {short_hash}"
        )
        return 0

    out_path = Path(args.out) if args.out else target
    if not args.out:
        ts = datetime.datetime.now(datetime.timezone.utc).strftime("%Y%m%dT%H%M%SZ")
        bak = target.with_name(f"{target.name}.bak-{ts}")
        shutil.copy2(target, bak)
        print(f"backup: {bak}")
    atomic_write(out_path, new_bytes)
    print(f"patched: {out_path} ({len(new_bytes)} B, sha256={new_sha})")
    print(f"suggested immutable name: worker-{short_hash}.js")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
