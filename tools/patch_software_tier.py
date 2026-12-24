#!/usr/bin/env python3
"""Idempotent patcher for Krunk frontend software render performance.

Patches three targets in dist/ (atomic temp+os.replace, never mutates live/
or hardlinked copies):
  1. index.html (__KRUNK_PERF_DEFAULTS__ -> __KRUNK_RENDER_TIER_V1__):
     - Adds window.__krDetectRenderTier() probing WebGL2 renderer string
       (WEBGL_debug_renderer_info UNMASKED_RENDERER_WEBGL, fallback RENDERER)
       and immediately calling WEBGL_lose_context.loseContext().
     - Supports ?tier=software|integrated|hardware|auto,
       localStorage.kr_render_tier, and ?shadows=1 / localStorage.kr_force_shadows.
     - Classifies software (/SwiftShader|llvmpipe|softpipe|lavapipe|Mesa Offscreen|Software|Microsoft Basic Render/i),
       integrated (/Intel|UHD|Iris|HD Graphics|Vega\\s*[0-9]|Radeon\\(TM\\)\\s*Graphics|Apple M\\d|Adreno|Mali|PowerVR/i),
       and hardware (discrete GPUs).
     - On software tier: disables static shadow bake (shadows, softShad,
       highResShad, shadowsDynamic) unless ?shadows=1 / kr_force_shadows='1',
       sets lowSpec, lighting=0, ambientShading=false, particles=false,
       postProcessing=false, antiAlias=false, mapDet=false, textureAnim=false,
       objectAnim=false, reflection=1, renderDist=60, particlesDist=40, and
       resolution=0.5 (2.25x fewer pixels than 0.75, 4x fewer than 1.0).
     - Preserves user settings on integrated/hardware tiers, only defaulting
       resolution to 0.75 (integrated) or 1 (hardware) when unset.
     - Exposes window.__krRenderTier and logs one `kr-tier` line.
  2. glcache-<hash>.js (__KRUNK_GLCACHE_ASYNC_V1__):
     - Defers getUniformLocation(prog, 'kr_glfy' / 'kr_glfh') out of
       linkProgram() to first draw so KHR_parallel_shader_compile can link
       shaders asynchronously instead of blocking synchronously on every link.
     - Respects `nodirect` on software tier to skip kr_glfy shader rewrites
       and uniform lookups completely.
     - Adds `willReadFrequently: true` for OffscreenCanvas 2D contexts on
       software tier (or worker 2D scratch canvases) to eliminate synchronous
       ANGLE/SwiftShader ReadPixels stalls during getImageData decoding.
     - Tracks link count/total/max ms and readPixels count/total ms in
       globalThis.__krGlStats.
  3. worker-<hash>.js (__KRUNK_WORKER_TIER_V1__):
     - Detects software renderer before installGlCache() (honoring ?tier= and
       ?direct=1 overrides).
     - On software tier (unless ?direct=1), appends ` nodirect` to
       globalThis.__krGlOpts so glcache skips dead kr_glfy shader rewrites and
       uses powerPreference: 'low-power'.
     - Exposes globalThis.__krRenderTier and logs `kr-tier` in the worker.

Supports --dry-run, --backup (default), --revert, and JS module syntax checks.
Does NOT deploy to edge, does NOT commit, does NOT touch live/.
"""

from __future__ import annotations

import argparse
import datetime as dt
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

IDX_MARKER = "/*__KRUNK_RENDER_TIER_V1__*/"
GL_MARKER = "/*__KRUNK_GLCACHE_ASYNC_V1__*/"
WK_MARKER = "/*__KRUNK_WORKER_TIER_V1__*/"

IDX_ORIG = (
    "<script>/*__KRUNK_PERF_DEFAULTS__*/(function(){try{"
    "if(localStorage.getItem('kr_perf_v3')!=='1'){"
    "var d={kro_setngss_lowSpec:'true',kro_setngss_lighting:'0',kro_setngss_shadows:'false',"
    "kro_setngss_softShad:'false',kro_setngss_highResShad:'false',kro_setngss_shadowsDynamic:'false',"
    "kro_setngss_ambientShading:'false',kro_setngss_particles:'false',kro_setngss_postProcessing:'false'};"
    "for(var k in d){localStorage.setItem(k,d[k]);}"
    "localStorage.setItem('kr_perf_v3','1');}"
    "if(localStorage.getItem('kro_setngss_resolution')===null)"
    "localStorage.setItem('kro_setngss_resolution','0.75');"
    "}catch(e){}})();</script>"
)

IDX_NEW = (
    "<script>"
    + IDX_MARKER
    + "(function(){try{"
    "var q=window.URLSearchParams?new URLSearchParams(location.search):null;"
    "var swRe=/SwiftShader|llvmpipe|softpipe|lavapipe|Mesa Offscreen|Software|Microsoft Basic Render/i;"
    "var igRe=/Intel|UHD|Iris|HD Graphics|Vega\\s*[0-9]|Radeon\\(TM\\)\\s*Graphics|Apple M\\d|Adreno|Mali|PowerVR/i;"
    "function probe(){try{if(typeof WebGL2RenderingContext==='undefined')return '';"
    "var c=document.createElement('canvas');c.width=1;c.height=1;"
    "var g=c.getContext('webgl2',{alpha:false,depth:false,stencil:false,antialias:false});"
    "if(!g)return '';var r='';try{var e=g.getExtension('WEBGL_debug_renderer_info');"
    "r=e?String(g.getParameter(e.UNMASKED_RENDERER_WEBGL)||''):String(g.getParameter(g.RENDERER)||'');}catch(x){}"
    "try{var lc=g.getExtension('WEBGL_lose_context');if(lc)lc.loseContext();}catch(x){}"
    "return r;}catch(x){return '';}}"
    "function classify(r,ov){if(ov==='software'||ov==='integrated'||ov==='hardware')return {tier:ov,source:'override'};"
    "if(!r||swRe.test(r))return {tier:'software',source:r?'renderer':'no-webgl2'};"
    "if(igRe.test(r))return {tier:'integrated',source:'renderer'};"
    "return {tier:'hardware',source:'renderer'};}"
    "window.__krDetectRenderTier=function(ov){var r=probe();var c=classify(r,ov);"
    "return {tier:c.tier,source:c.source,renderer:r};};"
    "var ov=((q&&q.get('tier'))||localStorage.getItem('kr_render_tier')||'auto').toLowerCase();"
    "var info=window.__krDetectRenderTier(ov);"
    "var forceShad=(q&&(q.get('shadows')==='1'||q.get('shadows')==='true'))||localStorage.getItem('kr_force_shadows')==='1';"
    "var applied=false;"
    "if(info.tier==='software'){"
    "var sw={kro_setngss_lowSpec:'true',kro_setngss_lighting:'0',kro_setngss_ambientShading:'false',"
    "kro_setngss_particles:'false',kro_setngss_postProcessing:'false',kro_setngss_antiAlias:'false',"
    "kro_setngss_mapDet:'false',kro_setngss_textureAnim:'false',kro_setngss_objectAnim:'false',"
    "kro_setngss_reflection:'1',kro_setngss_renderDist:'60',kro_setngss_particlesDist:'40'};"
    "if(!forceShad){sw.kro_setngss_shadows='false';sw.kro_setngss_softShad='false';"
    "sw.kro_setngss_highResShad='false';sw.kro_setngss_shadowsDynamic='false';}"
    "for(var k in sw){localStorage.setItem(k,sw[k]);}"
    "var resOv=q&&q.get('res');localStorage.setItem('kro_setngss_resolution',resOv||'0.5');"
    "localStorage.setItem('kr_perf_v4_tier','software');applied=true;"
    "}else if(info.tier==='integrated'){"
    "if(localStorage.getItem('kro_setngss_resolution')===null)localStorage.setItem('kro_setngss_resolution','0.75');"
    "localStorage.setItem('kr_perf_v4_tier','integrated');"
    "}else{"
    "if(localStorage.getItem('kro_setngss_resolution')===null)localStorage.setItem('kro_setngss_resolution','1');"
    "localStorage.setItem('kr_perf_v4_tier','hardware');}"
    "if(localStorage.getItem('kr_perf_v3')!=='1')localStorage.setItem('kr_perf_v3','1');"
    "var res=localStorage.getItem('kro_setngss_resolution')||'0.75';"
    "window.__krRenderTier={tier:info.tier,source:info.source,renderer:info.renderer,forcedShadows:!!forceShad,resolution:res,applied:applied};"
    "try{console.info('kr-tier '+info.tier+' ('+info.source+') res='+res+' shadows='+(forceShad?'opt-in':(localStorage.getItem('kro_setngss_shadows')==='true'?'on':'off'))+' renderer='+info.renderer);}catch(x){}"
    "}catch(e){}})();</script>"
)

GL_GETCTX_ORIG = (
    "for(const aE of[globalThis['OffscreenCanvas'],globalThis['HTMLCanvasElement']]){"
    "const aF=aE&&aE['prototype']['getContext'];if(!aF)continue;"
    "aE['prototype']['getContext']=function(aG,aH){"
    "if(aG==='webgl2')aH={...aH||{},'alpha':![],'depth':c,'stencil':![],'antialias':![],'powerPreference':'high-performance'};"
    "return aF['call'](this,aG,aH);};}"
)

GL_GETCTX_NEW = (
    GL_MARKER
    + "const __krIsSw=(globalThis['__krRenderTier']&&globalThis['__krRenderTier']['tier']==='software')||/nodirect/['test'](String(globalThis['__krGlOpts']||''));"
    "for(const aE of[globalThis['OffscreenCanvas'],globalThis['HTMLCanvasElement']]){"
    "const aF=aE&&aE['prototype']['getContext'];if(!aF)continue;"
    "aE['prototype']['getContext']=function(aG,aH){"
    "if(aG==='webgl2')aH={...aH||{},'alpha':![],'depth':c,'stencil':![],'antialias':![],'preserveDrawingBuffer':![],'powerPreference':__krIsSw?'low-power':'high-performance'};"
    "else if(aG==='2d'&&(__krIsSw||typeof OffscreenCanvas!=='undefined'&&this instanceof OffscreenCanvas))"
    "aH={...aH||{},'willReadFrequently':!![]};"
    "return aF['call'](this,aG,aH);};}"
)

GL_LINK_ORIG = (
    "const ao=globalThis['__krGlStats']={'links':0x0};"
    "a8('linkProgram',function(aI){"
    "if(++ao['links']%0xa===0x0)console['info']('kr-gl\\x20links',ao['links']);"
    "const aJ=B(this);if(aJ['prog']===aI)aJ['prog']=w;"
    "const aK=f['linkProgram']['call'](this,aI);"
    "if(!c||!aI)return aK;"
    "const aL=f['getUniformLocation']['call'](this,aI,'kr_glfy');if(!aL)return aK;"
    "const aM=f['getUniformLocation']['call'](this,aI,'kr_glfh');"
    "f['useProgram']['call'](this,aI),f['uniform1f']['call'](this,aL,-0x1);"
    "if(aM)f['uniform1f']['call'](this,aM,0x0);"
    "return f['useProgram']['call'](this,aJ['prog']===w?null:aJ['prog']),"
    "Q['set'](aI,{'fy':aL,'fh':aM,'cy':-0x1,'ch':0x0}),aK;});"
)

GL_LINK_NEW = (
    "const ao=globalThis['__krGlStats']={'links':0x0,'linkMs':0x0,'linkMaxMs':0x0,'readPixels':0x0,'readPixelsMs':0x0,'nodirect':!c,'tier':(globalThis['__krRenderTier']&&globalThis['__krRenderTier']['tier'])||'auto'};"
    "const __krLazyFy=(gl,st,pr)=>{"
    "if(!c||!pr||Q['get'](pr)!==null)return;"
    "const fy=f['getUniformLocation']['call'](gl,pr,'kr_glfy');"
    "if(!fy){Q['delete'](pr);return;}"
    "const fh=f['getUniformLocation']['call'](gl,pr,'kr_glfh');"
    "f['useProgram']['call'](gl,pr),f['uniform1f']['call'](gl,fy,-0x1);"
    "if(fh)f['uniform1f']['call'](gl,fh,0x0);"
    "st['prog']=pr,Q['set'](pr,{'fy':fy,'fh':fh,'cy':-0x1,'ch':0x0});};"
    "a8('linkProgram',function(aI){"
    "const _t0=performance['now']();"
    "const aJ=B(this);if(aJ['prog']===aI)aJ['prog']=w;"
    "const aK=f['linkProgram']['call'](this,aI);"
    "const _dt=performance['now']()-_t0;"
    "ao['links']++,ao['linkMs']+=_dt;if(_dt>ao['linkMaxMs'])ao['linkMaxMs']=_dt;"
    "if(ao['links']%0xa===0x0)console['info']('kr-gl\\x20links',ao['links'],ao['linkMs']['toFixed'](0x1)+'ms');"
    "if(c&&aI)Q['set'](aI,null);"
    "return aK;});"
)

GL_A6_ORIG = "const aL=Q['get'](aJ['prog']);if(aL){"
GL_A6_NEW = (
    "if(c&&aJ['prog']&&Q['get'](aJ['prog'])===null)__krLazyFy(aI,aJ,aJ['prog']);"
    "const aL=Q['get'](aJ['prog']);if(aL){"
)

GL_RP_ORIG = "ab(['readPixels','readBuffer'],(aK,aL)=>{H(aK,aL,0x88eb),a1(aK,aL,0x2);})"
GL_RP_NEW = (
    "ab(['readBuffer'],(aK,aL)=>{H(aK,aL,0x88eb),a1(aK,aL,0x2);}),"
    "a8('readPixels',function(){const _t0=performance['now'](),_st=B(this);"
    "H(this,_st,0x88eb),a1(this,_st,0x2);"
    "const _r=f['readPixels']['apply'](this,arguments);"
    "ao['readPixels']++,ao['readPixelsMs']+=performance['now']()-_t0;return _r;})"
)

WK_START_ORIG = (
    "if(/[?&]nodirect(=1|=true|&|$)/['test'](init['href']||''))"
    "globalThis['__krGlOpts']=(globalThis['__krGlOpts']||'')+' nodirect';"
    "if(!/[?&]glcache=0(&|$)/['test'](init['href']||''))installGlCache();"
)

WK_START_NEW = (
    WK_MARKER
    + "{"
    "const _href=String(init['href']||'');"
    "const _q=new URLSearchParams((_href['split']('?')[0x1]||'')['split']('#')[0x0]);"
    "const _ov=(_q['get']('tier')||'')['toLowerCase']();"
    "let _ren='';"
    "try{const _c=new OffscreenCanvas(0x1,0x1)['getContext']('webgl2',{'alpha':![],'depth':![],'stencil':![]});"
    "if(_c){const _e=_c['getExtension']('WEBGL_debug_renderer_info');"
    "_ren=_e?String(_c['getParameter'](_e['UNMASKED_RENDERER_WEBGL'])||''):String(_c['getParameter'](_c['RENDERER'])||'');"
    "const _lc=_c['getExtension']('WEBGL_lose_context');if(_lc)_lc['loseContext']();}}catch(_x){}"
    "const _swRe=/SwiftShader|llvmpipe|softpipe|lavapipe|Mesa Offscreen|Software|Microsoft Basic Render/i;"
    "const _igRe=/Intel|UHD|Iris|HD Graphics|Vega\\s*[0-9]|Radeon\\(TM\\)\\s*Graphics|Apple M\\d|Adreno|Mali|PowerVR/i;"
    "const _tier=(_ov==='software'||_ov==='integrated'||_ov==='hardware')?_ov:(!_ren||_swRe['test'](_ren))?'software':_igRe['test'](_ren)?'integrated':'hardware';"
    "globalThis['__krRenderTier']={'tier':_tier,'renderer':_ren,'source':_ov?'override':(_ren?'renderer':'no-webgl2')};"
    "const _forceDirect=/[?&]direct(=1|=true|&|$)/['test'](_href);"
    "if(/[?&]nodirect(=1|=true|&|$)/['test'](_href)||(_tier==='software'&&!_forceDirect))"
    "globalThis['__krGlOpts']=(globalThis['__krGlOpts']||'')+' nodirect';"
    "console['info']('kr-tier-worker '+_tier+' nodirect='+(/nodirect/['test'](String(globalThis['__krGlOpts']||''))?'1':'0')+' renderer='+_ren);"
    "}"
    "if(!/[?&]glcache=0(&|$)/['test'](init['href']||''))installGlCache();"
)


def atomic_write(path: Path, data: str) -> None:
    raw = data.encode("utf-8")
    mode = path.stat().st_mode & 0o777
    fd, tmp_name = tempfile.mkstemp(dir=str(path.parent), prefix=f".{path.name}.")
    try:
        with os.fdopen(fd, "wb") as f:
            f.write(raw)
        os.chmod(tmp_name, mode)
        os.replace(tmp_name, path)
    except Exception:
        if os.path.exists(tmp_name):
            os.unlink(tmp_name)
        raise


def check_js_syntax(path: Path, content: str) -> None:
    proc = subprocess.run(
        ["node", "--input-type=module", "--check"],
        input=content,
        text=True,
        capture_output=True,
        check=False,
    )
    if proc.returncode != 0:
        raise RuntimeError(f"JS syntax check failed for {path}:\n{proc.stderr}")


def find_active_bundle(dist: Path, stem: str) -> Path:
    idx = (dist / "index.html").read_text("utf-8")
    m = re.search(rf'"{re.escape(stem)}\.js":"({re.escape(stem)}-[0-9a-f]{{12}}\.js)"', idx)
    if not m:
        raise RuntimeError(f"Could not find {stem}.js entry in {dist / 'index.html'} KR_FILES")
    p = dist / m.group(1)
    if not p.is_file():
        raise RuntimeError(f"Referenced bundle does not exist: {p}")
    return p


def apply_pair(name: str, text: str, marker: str, pairs: list[tuple[str, str, str]], revert: bool) -> tuple[str, str]:
    if not revert and marker in text:
        return text, f"{name}: already patched (no-op)"
    if revert and marker not in text:
        return text, f"{name}: not patched (no-op)"

    out = text
    for label, orig, new in pairs:
        src = new if revert else orig
        dst = orig if revert else new
        cnt = out.count(src)
        if cnt != 1:
            raise RuntimeError(f"{name}/{label}: expected 1 match for {'revert' if revert else 'patch'}, found {cnt}")
        out = out.replace(src, dst, 1)
    return out, f"{name}: {'reverted' if revert else 'patched'} ({len(pairs)} site(s))"


def main() -> int:
    ap = argparse.ArgumentParser(description="Patch Krunk frontend software render tier and async glcache.")
    ap.add_argument("--dist", type=Path, default=Path("/home/dev/src/krunker-frontend/dist"))
    ap.add_argument("--dry-run", action="store_true")
    ap.add_argument("--revert", action="store_true")
    ap.add_argument("--no-backup", action="store_true")
    args = ap.parse_args()

    dist = args.dist.resolve()
    idx_path = dist / "index.html"
    gl_path = find_active_bundle(dist, "glcache")
    wk_path = find_active_bundle(dist, "worker")

    targets = [
        (
            "index.html",
            idx_path,
            IDX_MARKER,
            [("perf_defaults", IDX_ORIG, IDX_NEW)],
            False,
        ),
        (
            gl_path.name,
            gl_path,
            GL_MARKER,
            [
                ("getContext", GL_GETCTX_ORIG, GL_GETCTX_NEW),
                ("linkProgram", GL_LINK_ORIG, GL_LINK_NEW),
                ("lazy_fy_draw", GL_A6_ORIG, GL_A6_NEW),
                ("readPixels_stats", GL_RP_ORIG, GL_RP_NEW),
            ],
            True,
        ),
        (
            wk_path.name,
            wk_path,
            WK_MARKER,
            [("start_tier", WK_START_ORIG, WK_START_NEW)],
            True,
        ),
    ]

    ts = dt.datetime.now(dt.timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    planned: list[tuple[Path, str, str, bool]] = []
    for name, path, marker, pairs, is_js in targets:
        orig_text = path.read_text("utf-8")
        new_text, msg = apply_pair(name, orig_text, marker, pairs, args.revert)
        changed = new_text != orig_text
        if changed and is_js:
            check_js_syntax(path, new_text)
        planned.append((path, new_text, msg, changed))
        print(msg)

    if args.dry_run:
        print("dry-run: no files written")
        return 0

    for path, new_text, _, changed in planned:
        if not changed:
            continue
        if not args.no_backup:
            bak = path.with_name(f"{path.name}.bak-{ts}")
            shutil.copy2(path, bak)
            print(f"backup: {bak}")
        atomic_write(path, new_text)
        print(f"wrote: {path} ({len(new_text.encode('utf-8'))} B)")

    return 0


if __name__ == "__main__":
    sys.exit(main())
