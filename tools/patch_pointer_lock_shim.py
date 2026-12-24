#!/usr/bin/env python3
"""Idempotent JS shim patcher (V2) for Krunk frontend main-<hash>.js.

Why V2 exists (proven on live Burg under Brave 158.1.100.58 + Xvfb):
  - In Chromium/Brave, pressing Escape while pointer-locked releases the lock
    WITHOUT delivering keydown Escape to the page. V1 therefore treated a
    deliberate Escape unlock as a dropped lock (`plc_drop_armed`) and stole
    pointer lock back 19.2 seconds later when the player pressed 'a'.
  - On live Burg, death itself did NOT drop pointer lock; round end did, via
    OUT['POINTER_LOCK'](false) followed ~2 ms later by pointerlockchange
    (unlocked), leaving the drop state armed across the CLICK TO PLAY screen.

V2 state machine:
  1. Tracks __krHadLock, __krLastEscAt, __krLastOutFalseAt,
     __krDeliberateUnlock, __krGameDropped, and logs events into
     globalThis.__krLockEvents (64-entry ring buffer).
  2. Never arms __krGameDropped from pointerlockchange (unlocked) alone.
     A pointerlockchange to unlocked is treated as a deliberate user release
     (__krDeliberateUnlock=true, __krGameDropped=false, wantLock=false) UNLESS
     it arrived within 500 ms of OUT['POINTER_LOCK'](false) with no recent
     Escape, not blurred, not hidden, and not in text input.
  3. Never re-arms or requests pointer lock on an unrelated keydown (e.g. 'a').
     `userGesture()` only honors `wantLock` (set by the game).
  4. On a mouse click (mousedown/mouseup) on canvas after a game-driven drop
     (__krGameDropped && !__krDeliberateUnlock && !textInputActive), re-arms
     wantLock=true, clears __krGameDropped=false, and calls tryPointerLock()
     inside the real user gesture so round-end CLICK TO PLAY always re-acquires
     lock without leaving state stuck armed across rounds.
  5. Also clears __krGameDropped and re-requests lock on OUT['POINTER_LOCK'](true)
     and OUT['CURSOR']('none') while __krGameDropped && !__krDeliberateUnlock.
  6. Clears __krGameDropped and sets __krDeliberateUnlock=true on Escape keydown
     (Firefox), window blur, visibilitychange (hidden), OUT['TEXT_INPUT'](true),
     and OUT['NAVIGATE'].
  7. In tryPointerLock(), logs NotAllowedError/SecurityError rejections
     (`req_blocked`) and skips the redundant fallback call.

Supports:
  - Direct patch from unpatched main-<hash>.js -> V2
  - Clean in-place upgrade from V1 (`/*__KRUNK_PLOCK_SHIM_V1__*/`) -> V2
  - Idempotent no-op when V2 (`/*__KRUNK_PLOCK_SHIM_V2__*/`) is already present
  - --dry-run, --backup, --revert, atomic temp+os.replace, and
    `node --input-type=module --check` syntax validation.

Does NOT deploy to edge, does NOT touch live/ or hardlinked copies.
"""

from __future__ import annotations

import argparse
import datetime as dt
import hashlib
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

V1_MARKER = "/*__KRUNK_PLOCK_SHIM_V1__*/"
V2_MARKER = "/*__KRUNK_PLOCK_SHIM_V2__*/"
V3_MARKER = "/*__KRUNK_PLOCK_SHIM_V3__*/"

# (name, original_exact, v1_exact) - used only to cleanly upgrade V1 -> V2
V1_REPLACEMENTS: list[tuple[str, str, str]] = [
    (
        "state_vars",
        "wantLock=![],mouseHeld=![]",
        (
            V1_MARKER
            + "wantLock=![],__krLockDropped=![],__krDeliberateUnlock=![],__krLastEscAt=0x0,__krHadLock=![],"
            "__krLockLog=(e,x)=>{try{const a=globalThis['__krLockEvents']||(globalThis['__krLockEvents']=[]);"
            "if(a['length']>=0x40)a['shift']();"
            "a['push']({'t':Math['round'](performance['now']()),'ev':e,'locked':document['pointerLockElement']===canvas,"
            "'want':wantLock,'dropped':__krLockDropped,'delib':__krDeliberateUnlock,'x':x||''});}catch{}},"
            "mouseHeld=![]"
        ),
    ),
    (
        "tryPointerLock",
        (
            "function tryPointerLock(){if(document['pointerLockElement']===canvas)return;"
            "const a=()=>{try{const b=canvas['requestPointerLock']();"
            "if(b&&b['catch'])b['catch'](()=>{});}catch{}};"
            "try{const b=canvas['requestPointerLock']({'unadjustedMovement':![]});"
            "if(b&&b['catch'])b['catch'](a);}catch{a();}}"
        ),
        (
            "function tryPointerLock(){if(document['pointerLockElement']===canvas)return;"
            "__krLockLog('req_try');"
            "const a=()=>{try{const b=canvas['requestPointerLock']();"
            "if(b&&b['catch'])b['catch'](e=>__krLockLog('req_fb_err',e&&e['name']));}catch(e){__krLockLog('req_fb_throw',e&&e['name']);}};"
            "try{const b=canvas['requestPointerLock']({'unadjustedMovement':![]});"
            "if(b&&b['catch'])b['catch'](e=>{const n=e&&e['name']||'';"
            "if(n==='NotAllowedError'||n==='SecurityError'){__krLockLog('req_blocked',n);return;}"
            "__krLockLog('req_fallback',n);a();});}catch{a();}}"
        ),
    ),
    (
        "userGesture",
        "audio['unlock']();if(wantLock)tryPointerLock();",
        "audio['unlock']();if(wantLock||(__krLockDropped&&!__krDeliberateUnlock&&!textInputActive))tryPointerLock();",
    ),
    (
        "onKey_gesture",
        "if(b)userGesture();",
        (
            "if(b){if(a['code']==='Escape'||c===0x1b){__krLastEscAt=Date['now'](),__krDeliberateUnlock=!![],__krLockDropped=![];"
            "__krLockLog('esc_down');}"
            "else if(__krLockDropped&&!__krDeliberateUnlock&&!textInputActive){wantLock=!![];}"
            "userGesture();}"
        ),
    ),
    (
        "onMouseButton_up",
        "else{if(wantLock)tryPointerLock();}",
        "else{if(wantLock||(__krLockDropped&&!__krDeliberateUnlock&&!textInputActive))tryPointerLock();}",
    ),
    (
        "out_pointer_lock",
        (
            "case OUT['POINTER_LOCK']:{const g=d['flag']();d['flag'](),wantLock=g;"
            "if(g)tryPointerLock();else{if(document['pointerLockElement'])document['exitPointerLock']();}break;}"
        ),
        (
            "case OUT['POINTER_LOCK']:{const g=d['flag']();d['flag']();"
            "__krLockLog(g?'out_lock_true':'out_lock_false');"
            "if(g){__krDeliberateUnlock=![],__krLockDropped=![],wantLock=!![];tryPointerLock();}"
            "else{const __wasLocked=document['pointerLockElement']===canvas||__krHadLock,"
            "__recentEsc=(Date['now']()-__krLastEscAt)<0x3e8;"
            "wantLock=![];"
            "if(__wasLocked&&!__recentEsc&&!__krDeliberateUnlock&&!textInputActive&&!document['hidden']&&document['hasFocus']()){"
            "__krLockDropped=!![];__krLockLog('game_drop_armed');}"
            "if(document['pointerLockElement'])document['exitPointerLock']();}break;}"
        ),
    ),
    (
        "out_cursor",
        "case OUT['CURSOR']:canvas['style']['cursor']=d['str']()||'default';break;",
        (
            "case OUT['CURSOR']:{const __cur=d['str']()||'default';canvas['style']['cursor']=__cur;"
            "if(__cur==='none'&&__krLockDropped&&!__krDeliberateUnlock&&!textInputActive&&document['pointerLockElement']!==canvas){"
            "__krLockLog('cursor_none_relock');wantLock=!![];tryPointerLock();}break;}"
        ),
    ),
    (
        "out_text_input",
        "case OUT['TEXT_INPUT']:{const o=d['flag'](),",
        "case OUT['TEXT_INPUT']:{const o=d['flag']();if(o){__krDeliberateUnlock=!![],__krLockDropped=![];__krLockLog('text_input_open');}const ",
    ),
    (
        "out_navigate",
        "case OUT['NAVIGATE']:{const M=d['str']();audio['reset'](),wantLock=![];",
        "case OUT['NAVIGATE']:{const M=d['str']();audio['reset'](),wantLock=![],__krDeliberateUnlock=!![],__krLockDropped=![];__krLockLog('navigate');",
    ),
    (
        "visibility_blur_plc",
        (
            "document['addEventListener']('visibilitychange',()=>batch['push'](IN['VISIBILITY'],document['hidden']?0x1:0x0)),"
            "window['addEventListener']('focus',()=>batch['push'](IN['FOCUS'],0x1)),"
            "window['addEventListener']('blur',()=>batch['push'](IN['FOCUS'],0x0));"
            "const b=()=>{const d=document['pointerLockElement']===canvas;if(!d)wantLock=![];"
            "batch['push'](IN['POINTER_LOCK'],d?0x1:0x0);};"
        ),
        (
            "document['addEventListener']('visibilitychange',()=>{if(document['hidden']){__krDeliberateUnlock=!![],__krLockDropped=![];"
            "__krLockLog('hidden');}batch['push'](IN['VISIBILITY'],document['hidden']?0x1:0x0);}),"
            "window['addEventListener']('focus',()=>batch['push'](IN['FOCUS'],0x1)),"
            "window['addEventListener']('blur',()=>{__krDeliberateUnlock=!![],__krLockDropped=![];"
            "__krLockLog('blur');batch['push'](IN['FOCUS'],0x0);});"
            "const b=()=>{const d=document['pointerLockElement']===canvas;"
            "__krLockLog(d?'plc_locked':'plc_unlocked');"
            "if(d){__krHadLock=!![],__krLockDropped=![],__krDeliberateUnlock=![];}"
            "else{const __recentEsc=(Date['now']()-__krLastEscAt)<0x3e8,__wasLocked=__krHadLock;"
            "__krHadLock=![],wantLock=![];"
            "if(__wasLocked&&!__recentEsc&&!__krDeliberateUnlock&&!textInputActive&&!document['hidden']&&document['hasFocus']()){"
            "__krLockDropped=!![];__krLockLog('plc_drop_armed');}"
            "else{__krLockDropped=![];}}"
            "batch['push'](IN['POINTER_LOCK'],d?0x1:0x0);};"
        ),
    ),
]

# (name, original_exact, v2_exact)
V2_REPLACEMENTS: list[tuple[str, str, str]] = [
    (
        "state_vars",
        "wantLock=![],mouseHeld=![]",
        (
            V2_MARKER
            + "wantLock=![],__krGameDropped=![],__krDeliberateUnlock=![],__krLastEscAt=0x0,"
            "__krLastOutFalseAt=0x0,__krHadLock=![],"
            "__krLockLog=(e,x)=>{try{const a=globalThis['__krLockEvents']||(globalThis['__krLockEvents']=[]);"
            "if(a['length']>=0x40)a['shift']();"
            "a['push']({'t':Math['round'](performance['now']()),'ev':e,'locked':document['pointerLockElement']===canvas,"
            "'want':wantLock,'gameDropped':__krGameDropped,'delib':__krDeliberateUnlock,'x':x||''});}catch{}},"
            "mouseHeld=![]"
        ),
    ),
    (
        "tryPointerLock",
        (
            "function tryPointerLock(){if(document['pointerLockElement']===canvas)return;"
            "const a=()=>{try{const b=canvas['requestPointerLock']();"
            "if(b&&b['catch'])b['catch'](()=>{});}catch{}};"
            "try{const b=canvas['requestPointerLock']({'unadjustedMovement':![]});"
            "if(b&&b['catch'])b['catch'](a);}catch{a();}}"
        ),
        (
            "function tryPointerLock(){if(document['pointerLockElement']===canvas)return;"
            "__krLockLog('req_try');"
            "const a=()=>{try{const b=canvas['requestPointerLock']();"
            "if(b&&b['catch'])b['catch'](e=>__krLockLog('req_fb_err',e&&e['name']));}catch(e){__krLockLog('req_fb_throw',e&&e['name']);}};"
            "try{const b=canvas['requestPointerLock']({'unadjustedMovement':![]});"
            "if(b&&b['catch'])b['catch'](e=>{const n=e&&e['name']||'';"
            "if(n==='NotAllowedError'||n==='SecurityError'){__krLockLog('req_blocked',n);return;}"
            "__krLockLog('req_fallback',n);a();});}catch{a();}}"
        ),
    ),
    (
        "onKey_gesture",
        "if(b)userGesture();",
        (
            "if(b){if(a['code']==='Escape'||c===0x1b){__krLastEscAt=Date['now'](),__krDeliberateUnlock=!![],"
            "__krGameDropped=![],wantLock=![];__krLockLog('esc_down');}"
            "userGesture();}"
        ),
    ),
    (
        "onMouseButton_down",
        "if(b){if(!textInputActive)canvas['focus']({'preventScroll':!![]});userGesture(c,d);}",
        (
            "if(b){if(!textInputActive)canvas['focus']({'preventScroll':!![]});"
            "if(__krGameDropped&&!__krDeliberateUnlock&&!textInputActive&&document['pointerLockElement']!==canvas){"
            "__krGameDropped=![],wantLock=!![];__krLockLog('click_relock');}"
            "userGesture(c,d);}"
        ),
    ),
    (
        "onMouseButton_up",
        "else{if(wantLock)tryPointerLock();}",
        (
            "else{if(__krGameDropped&&!__krDeliberateUnlock&&!textInputActive&&document['pointerLockElement']!==canvas){"
            "__krGameDropped=![],wantLock=!![];__krLockLog('mouseup_relock');}"
            "if(wantLock)tryPointerLock();}"
        ),
    ),
    (
        "out_pointer_lock",
        (
            "case OUT['POINTER_LOCK']:{const g=d['flag']();d['flag'](),wantLock=g;"
            "if(g)tryPointerLock();else{if(document['pointerLockElement'])document['exitPointerLock']();}break;}"
        ),
        (
            "case OUT['POINTER_LOCK']:{const g=d['flag']();d['flag']();"
            "__krLockLog(g?'out_lock_true':'out_lock_false');"
            "if(g){__krDeliberateUnlock=![],__krGameDropped=![],wantLock=!![];tryPointerLock();}"
            "else{const __wasLocked=document['pointerLockElement']===canvas||__krHadLock,"
            "__recentEsc=(Date['now']()-__krLastEscAt)<0x3e8;"
            "__krLastOutFalseAt=Date['now'](),wantLock=![];"
            "if(__wasLocked&&!__recentEsc&&!__krDeliberateUnlock&&!textInputActive&&!document['hidden']&&document['hasFocus']()){"
            "__krGameDropped=!![];__krLockLog('game_drop_armed');}"
            "else{__krGameDropped=![];}"
            "if(document['pointerLockElement'])document['exitPointerLock']();}break;}"
        ),
    ),
    (
        "out_cursor",
        "case OUT['CURSOR']:canvas['style']['cursor']=d['str']()||'default';break;",
        (
            "case OUT['CURSOR']:{const __cur=d['str']()||'default';canvas['style']['cursor']=__cur;"
            "if(__cur==='none'&&__krGameDropped&&!__krDeliberateUnlock&&!textInputActive&&document['pointerLockElement']!==canvas){"
            "__krGameDropped=![],wantLock=!![];__krLockLog('cursor_none_relock');tryPointerLock();}break;}"
        ),
    ),
    (
        "out_text_input",
        "case OUT['TEXT_INPUT']:{const o=d['flag'](),",
        "case OUT['TEXT_INPUT']:{const o=d['flag']();if(o){__krDeliberateUnlock=!![],__krGameDropped=![],wantLock=![];__krLockLog('text_input_open');}const ",
    ),
    (
        "out_navigate",
        "case OUT['NAVIGATE']:{const M=d['str']();audio['reset'](),wantLock=![];",
        "case OUT['NAVIGATE']:{const M=d['str']();audio['reset'](),wantLock=![],__krDeliberateUnlock=!![],__krGameDropped=![];__krLockLog('navigate');",
    ),
    (
        "visibility_blur_plc",
        (
            "document['addEventListener']('visibilitychange',()=>batch['push'](IN['VISIBILITY'],document['hidden']?0x1:0x0)),"
            "window['addEventListener']('focus',()=>batch['push'](IN['FOCUS'],0x1)),"
            "window['addEventListener']('blur',()=>batch['push'](IN['FOCUS'],0x0));"
            "const b=()=>{const d=document['pointerLockElement']===canvas;if(!d)wantLock=![];"
            "batch['push'](IN['POINTER_LOCK'],d?0x1:0x0);};"
        ),
        (
            "document['addEventListener']('visibilitychange',()=>{if(document['hidden']){__krDeliberateUnlock=!![],__krGameDropped=![],wantLock=![];"
            "__krLockLog('hidden');}batch['push'](IN['VISIBILITY'],document['hidden']?0x1:0x0);}),"
            "window['addEventListener']('focus',()=>batch['push'](IN['FOCUS'],0x1)),"
            "window['addEventListener']('blur',()=>{__krDeliberateUnlock=!![],__krGameDropped=![],wantLock=![];"
            "__krLockLog('blur');batch['push'](IN['FOCUS'],0x0);});"
            "const b=()=>{const d=document['pointerLockElement']===canvas;"
            "__krLockLog(d?'plc_locked':'plc_unlocked');"
            "if(d){__krHadLock=!![],__krGameDropped=![],__krDeliberateUnlock=![];}"
            "else{const __recentEsc=(Date['now']()-__krLastEscAt)<0x3e8,"
            "__fromGame=(Date['now']()-__krLastOutFalseAt)<0x1f4;"
            "__krHadLock=![],wantLock=![];"
            "if(__fromGame&&!__recentEsc&&!__krDeliberateUnlock&&!textInputActive&&!document['hidden']&&document['hasFocus']()){"
            "__krGameDropped=!![];__krLockLog('plc_unlocked_by_game');}"
            "else{__krDeliberateUnlock=!![],__krGameDropped=![];__krLockLog('plc_unlocked_delib');}}"
            "batch['push'](IN['POINTER_LOCK'],d?0x1:0x0);};"
        ),
    ),
]


# (name, original_exact, v3_exact) - V2 state machine + single-flight guard in tryPointerLock()
V3_REPLACEMENTS: list[tuple[str, str, str]] = [
    (
        "state_vars",
        "wantLock=![],mouseHeld=![]",
        (
            V3_MARKER
            + "wantLock=![],__krGameDropped=![],__krDeliberateUnlock=![],__krLastEscAt=0x0,"
            "__krLastOutFalseAt=0x0,__krHadLock=![],__krLockInFlight=null,"
            "__krLockLog=(e,x)=>{try{const a=globalThis['__krLockEvents']||(globalThis['__krLockEvents']=[]);"
            "if(a['length']>=0x40)a['shift']();"
            "a['push']({'t':Math['round'](performance['now']()),'ev':e,'locked':document['pointerLockElement']===canvas,"
            "'want':wantLock,'gameDropped':__krGameDropped,'delib':__krDeliberateUnlock,'x':x||''});}catch{}},"
            "mouseHeld=![]"
        ),
    ),
    (
        "tryPointerLock",
        (
            "function tryPointerLock(){if(document['pointerLockElement']===canvas)return;"
            "const a=()=>{try{const b=canvas['requestPointerLock']();"
            "if(b&&b['catch'])b['catch'](()=>{});}catch{}};"
            "try{const b=canvas['requestPointerLock']({'unadjustedMovement':![]});"
            "if(b&&b['catch'])b['catch'](a);}catch{a();}}"
        ),
        (
            "function tryPointerLock(){if(document['pointerLockElement']===canvas){__krLockInFlight=null;return;}"
            "if(__krLockInFlight)return __krLockInFlight;"
            "__krLockLog('req_try');"
            "const __done=()=>{__krLockInFlight=null;};"
            "const a=()=>{try{const b=canvas['requestPointerLock']();"
            "if(b&&b['then'])return b['then'](__done,e=>{__done();__krLockLog('req_fb_err',e&&e['name']);});"
            "__done();return b;}catch(e){__done();__krLockLog('req_fb_throw',e&&e['name']);}};"
            "try{const b=canvas['requestPointerLock']({'unadjustedMovement':![]});"
            "if(b&&b['then']){const __p=b['then'](__done,e=>{const n=e&&e['name']||'';"
            "if(n==='NotAllowedError'||n==='SecurityError'){__done();__krLockLog('req_blocked',n);return;}"
            "__krLockLog('req_fallback',n);return a();});"
            "__krLockInFlight=__p;return __p;}"
            "__done();return b;}catch{return a();}}"
        ),
    ),
    (
        "onKey_gesture",
        "if(b)userGesture();",
        (
            "if(b){if(a['code']==='Escape'||c===0x1b){__krLastEscAt=Date['now'](),__krDeliberateUnlock=!![],"
            "__krGameDropped=![],wantLock=![],__krLockInFlight=null;__krLockLog('esc_down');}"
            "userGesture();}"
        ),
    ),
    (
        "onMouseButton_down",
        "if(b){if(!textInputActive)canvas['focus']({'preventScroll':!![]});userGesture(c,d);}",
        (
            "if(b){if(!textInputActive)canvas['focus']({'preventScroll':!![]});"
            "if(__krGameDropped&&!__krDeliberateUnlock&&!textInputActive&&document['pointerLockElement']!==canvas){"
            "__krGameDropped=![],wantLock=!![];__krLockLog('click_relock');}"
            "userGesture(c,d);}"
        ),
    ),
    (
        "onMouseButton_up",
        "else{if(wantLock)tryPointerLock();}",
        (
            "else{if(__krGameDropped&&!__krDeliberateUnlock&&!textInputActive&&document['pointerLockElement']!==canvas){"
            "__krGameDropped=![],wantLock=!![];__krLockLog('mouseup_relock');}"
            "if(wantLock)tryPointerLock();}"
        ),
    ),
    (
        "out_pointer_lock",
        (
            "case OUT['POINTER_LOCK']:{const g=d['flag']();d['flag'](),wantLock=g;"
            "if(g)tryPointerLock();else{if(document['pointerLockElement'])document['exitPointerLock']();}break;}"
        ),
        (
            "case OUT['POINTER_LOCK']:{const g=d['flag']();d['flag']();"
            "__krLockLog(g?'out_lock_true':'out_lock_false');"
            "if(g){__krDeliberateUnlock=![],__krGameDropped=![],wantLock=!![];tryPointerLock();}"
            "else{const __wasLocked=document['pointerLockElement']===canvas||__krHadLock,"
            "__recentEsc=(Date['now']()-__krLastEscAt)<0x3e8;"
            "__krLastOutFalseAt=Date['now'](),wantLock=![],__krLockInFlight=null;"
            "if(__wasLocked&&!__recentEsc&&!__krDeliberateUnlock&&!textInputActive&&!document['hidden']&&document['hasFocus']()){"
            "__krGameDropped=!![];__krLockLog('game_drop_armed');}"
            "else{__krGameDropped=![];}"
            "if(document['pointerLockElement'])document['exitPointerLock']();}break;}"
        ),
    ),
    (
        "out_cursor",
        "case OUT['CURSOR']:canvas['style']['cursor']=d['str']()||'default';break;",
        (
            "case OUT['CURSOR']:{const __cur=d['str']()||'default';canvas['style']['cursor']=__cur;"
            "if(__cur==='none'&&__krGameDropped&&!__krDeliberateUnlock&&!textInputActive&&document['pointerLockElement']!==canvas){"
            "__krGameDropped=![],wantLock=!![];__krLockLog('cursor_none_relock');tryPointerLock();}break;}"
        ),
    ),
    (
        "out_text_input",
        "case OUT['TEXT_INPUT']:{const o=d['flag'](),",
        "case OUT['TEXT_INPUT']:{const o=d['flag']();if(o){__krDeliberateUnlock=!![],__krGameDropped=![],wantLock=![],__krLockInFlight=null;__krLockLog('text_input_open');}const ",
    ),
    (
        "out_navigate",
        "case OUT['NAVIGATE']:{const M=d['str']();audio['reset'](),wantLock=![];",
        "case OUT['NAVIGATE']:{const M=d['str']();audio['reset'](),wantLock=![],__krDeliberateUnlock=!![],__krGameDropped=![],__krLockInFlight=null;__krLockLog('navigate');",
    ),
    (
        "visibility_blur_plc",
        (
            "document['addEventListener']('visibilitychange',()=>batch['push'](IN['VISIBILITY'],document['hidden']?0x1:0x0)),"
            "window['addEventListener']('focus',()=>batch['push'](IN['FOCUS'],0x1)),"
            "window['addEventListener']('blur',()=>batch['push'](IN['FOCUS'],0x0));"
            "const b=()=>{const d=document['pointerLockElement']===canvas;if(!d)wantLock=![];"
            "batch['push'](IN['POINTER_LOCK'],d?0x1:0x0);};"
        ),
        (
            "document['addEventListener']('visibilitychange',()=>{if(document['hidden']){__krDeliberateUnlock=!![],__krGameDropped=![],wantLock=![],__krLockInFlight=null;"
            "__krLockLog('hidden');}batch['push'](IN['VISIBILITY'],document['hidden']?0x1:0x0);}),"
            "window['addEventListener']('focus',()=>batch['push'](IN['FOCUS'],0x1)),"
            "window['addEventListener']('blur',()=>{__krDeliberateUnlock=!![],__krGameDropped=![],wantLock=![],__krLockInFlight=null;"
            "__krLockLog('blur');batch['push'](IN['FOCUS'],0x0);});"
            "const b=()=>{const d=document['pointerLockElement']===canvas;__krLockInFlight=null;"
            "__krLockLog(d?'plc_locked':'plc_unlocked');"
            "if(d){__krHadLock=!![],__krGameDropped=![],__krDeliberateUnlock=![];}"
            "else{const __recentEsc=(Date['now']()-__krLastEscAt)<0x3e8,"
            "__fromGame=(Date['now']()-__krLastOutFalseAt)<0x1f4;"
            "__krHadLock=![],wantLock=![];"
            "if(__fromGame&&!__recentEsc&&!__krDeliberateUnlock&&!textInputActive&&!document['hidden']&&document['hasFocus']()){"
            "__krGameDropped=!![];__krLockLog('plc_unlocked_by_game');}"
            "else{__krDeliberateUnlock=!![],__krGameDropped=![];__krLockLog('plc_unlocked_delib');}}"
            "batch['push'](IN['POINTER_LOCK'],d?0x1:0x0);};"
        ),
    ),
]

ACTIVE_REPLACEMENTS = V3_REPLACEMENTS


def sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def atomic_write(path: Path, data: bytes) -> None:
    fd, tmp_name = tempfile.mkstemp(dir=str(path.parent), prefix=f".{path.name}.")
    try:
        with os.fdopen(fd, "wb") as f:
            f.write(data)
        os.chmod(tmp_name, 0o644)
        os.replace(tmp_name, path)
    except Exception:
        if os.path.exists(tmp_name):
            os.unlink(tmp_name)
        raise


def syntax_check_js(path: Path) -> None:
    node = shutil.which("node")
    if not node:
        print("warn: node not found, skipping syntax check")
        return
    src = path.read_text(encoding="utf-8")
    proc = subprocess.run(
        [node, "--input-type=module", "--check"],
        input=src,
        capture_output=True,
        text=True,
        check=False,
    )
    if proc.returncode != 0:
        raise RuntimeError(f"node --check failed:\n{proc.stderr.strip()}")
    print(f"ok: node --input-type=module --check passed for {path}")


def revert_table(src: str, label: str, table: list[tuple[str, str, str]]) -> str:
    out = src
    for name, orig, patched in reversed(table):
        count = out.count(patched)
        if count != 1:
            raise ValueError(f"{label} anchor '{name}' matched {count} times (expected exactly 1)")
        out = out.replace(patched, orig, 1)
    return out


def revert_v1(src: str) -> str:
    return revert_table(src, "v1", V1_REPLACEMENTS)


def revert_v2(src: str) -> str:
    return revert_table(src, "v2", V2_REPLACEMENTS)


def apply_v3(src: str) -> str:
    out = src
    for name, orig, repl in V3_REPLACEMENTS:
        count = out.count(orig)
        if count != 1:
            raise ValueError(f"v3 anchor '{name}' matched {count} times (expected exactly 1)")
        out = out.replace(orig, repl, 1)
    return out


def default_backup_path(target: Path) -> Path:
    ts = dt.datetime.now(dt.timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    return target.with_name(f"{target.name}.bak-{ts}")


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Apply idempotent V2 pointer-lock shim to main-<hash>.js (or upgrade V1 -> V2)."
    )
    parser.add_argument(
        "js_path",
        type=Path,
        help="Path to main-<hash>.js (or a copy to patch)",
    )
    parser.add_argument(
        "--backup",
        type=Path,
        default=None,
        help="Backup path for original bytes (default: <js_path>.bak-<UTC_TIMESTAMP>)",
    )
    parser.add_argument(
        "--dry-run",
        action="store_true",
        help="Verify anchors and print hashes without writing files",
    )
    parser.add_argument(
        "--revert",
        action="store_true",
        help="Restore original bytes from --backup (or <js_path>.orig)",
    )
    args = parser.parse_args()

    js_path: Path = args.js_path
    if not js_path.is_file():
        print(f"error: file not found: {js_path}", file=sys.stderr)
        return 1

    if args.revert:
        backup_path = args.backup or js_path.with_name(js_path.name + ".orig")
        if not backup_path.is_file():
            print(f"error: backup not found: {backup_path}", file=sys.stderr)
            return 1
        orig = backup_path.read_bytes()
        orig_sha = sha256_bytes(orig)
        if not args.dry_run:
            atomic_write(js_path, orig)
        print(
            f"{'[dry-run] ' if args.dry_run else ''}reverted: {js_path} "
            f"sha256={orig_sha} bytes={len(orig)}"
        )
        return 0

    raw = js_path.read_bytes()
    before_sha = sha256_bytes(raw)
    try:
        src = raw.decode("utf-8")
    except UnicodeDecodeError as exc:
        print(f"error: invalid utf-8 in {js_path}: {exc}", file=sys.stderr)
        return 1

    if V3_MARKER in src:
        print(f"ok: already patched v3 ({js_path}) sha256={before_sha} bytes={len(raw)}")
        return 0

    mode = "unpatched -> v3"
    base_src = src
    if V2_MARKER in src:
        mode = "v2 -> v3"
        try:
            base_src = revert_v2(src)
        except ValueError as exc:
            print(f"error: failed to strip v2 shim: {exc}", file=sys.stderr)
            return 1
    elif V1_MARKER in src:
        mode = "v1 -> v3"
        try:
            base_src = revert_v1(src)
        except ValueError as exc:
            print(f"error: failed to strip v1 shim: {exc}", file=sys.stderr)
            return 1

    try:
        patched_src = apply_v3(base_src)
    except ValueError as exc:
        print(f"error: {exc}", file=sys.stderr)
        return 1

    patched_bytes = patched_src.encode("utf-8")
    after_sha = sha256_bytes(patched_bytes)
    new_name = f"main-{after_sha[:12]}.js"
    backup_path = args.backup or default_backup_path(js_path)

    print(f"patch: pointer-lock shim ({mode}, {len(V3_REPLACEMENTS)} anchors)")
    print(f"before: sha256={before_sha} bytes={len(raw)}")
    print(f"after:  sha256={after_sha} bytes={len(patched_bytes)} name={new_name}")
    print(f"delta:  {len(patched_bytes) - len(raw):+d} bytes")
    print(f"backup: {backup_path}")

    if args.dry_run:
        print("[dry-run] no files written")
        return 0

    if not backup_path.exists():
        atomic_write(backup_path, raw)
        print(f"ok: wrote backup {backup_path}")
    else:
        print(f"ok: kept existing backup {backup_path}")

    atomic_write(js_path, patched_bytes)
    print(f"ok: wrote patched {js_path}")
    try:
        syntax_check_js(js_path)
    except RuntimeError as exc:
        print(f"error: {exc}", file=sys.stderr)
        atomic_write(js_path, raw)
        print(f"reverted {js_path} after syntax check failure", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
