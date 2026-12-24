#!/usr/bin/env python3
"""Idempotent binary patcher for pkg-gl/kr_app_bg-7257fffe446c.wasm.

Patches fifteen nil-guard sites across five embedded bytecode chunks:
  1. Site 1 (jsrt/handlers): proto 0 (killPlayer), bc+0x0af6..0x0b9a
     (file 0xd08475..0xd08519, 164 B).
     Relocates bc+0x0af6..0x0b96 +4 B into the dead duplicate JUMP +1 at
     bc+0x0b96 and inserts JUMPIFNOT r25 -> 0x0d3a (1a 19 90 00) so nil
     weaponConfig[wId] skips S.melee, S.icnPad, S.icon, and up[13][S].
  2. Site 2 (jsrt/handlers): killedBy proto, bc+0x3076..0x309a
     (file 0xd0a9f5..0xd0aa19, 36 B).
     Inserts JUMPIFNOT r30 -> 0x31e6 (1a 1e 5b 00) before the four r30.melee
     reads (0x307a, 0x3092, 0x3112, 0x313e), replacing the dead falsy-branch
     GETTABLEKS r33 = r30['melee'] (8 B) with LOADNIL r33 (4 B).
  3. Site 3 (jsrt/handlers): killedBy proto, bc+0x302a..0x3052
     (file 0xd0a9a9..0xd0a9d1, 40 B).
     Guards GETTABLEKS r31 = r30['name'] (bc+0x303a) when both r27 (skin) and
     r30 (weaponConfig[f[0]]) are nil by reusing boolean r32 = up[1](r27).
  4. Site 4 (app-ui.js): death-ui icon proto, bc+0x53f1e..0x53f4a
     (file 0xbcdad8..0xbcdb04, 44 B).
     Inserts JUMPIFNOT r4 -> 0x5417a (1a 04 96 00) so nil weaponConfig[wId]
     returns '/img/death-ui/icon_0_1.png' instead of crashing on r4['melee']
     (0x53f2a, 0x53f42, 0x540de, 0x5416a) or r4['icon'] (0x541be).
  5. Site 5 (app-ui.js): killedBy proto, bc+0x54b36..0x54b62
     (file 0xbce6f0..0xbce71c, 44 B).
     Inserts JUMPIFNOT r20 -> 0x54ed6 (1a 14 e7 00) before the four r20.melee
     reads (0x54b42, 0x54b5a, 0x54ba2, 0x54cc6).
  6. Site 6 (Gun Game onKill chunk @ 0xe6a9a1): bc+0x057e..0x05da
     (file 0xe6b1a6..0xe6b202, 92 B; touches 0x57e, 0x592, and 0x59a..0x5da).
     Replaces duplicate GETTABLEKS r10 = r5['wId'] (8 B) with MOVE r10 = r11
     (4 B) to make room for JUMPIFNOT r7 -> 0x05da (1a 07 02 00) right before
     GETTABLEKS r7 = r7['melee'] (0x05d2).
  7. Site 7 (Mobile/HUD layout chunk @ 0x1291ea6): bc+0x15b1..0x1619
     (file 0x12937c0..0x1293828, 104 B).
     Caches up[2]['T'] in r10 to make room for JUMPIFNOT r5 -> 0x1719
     (1a 05 59 00), returning 'HAS_PRIMARY_OR_SECONDARY' when weaponConfig[key]
     is nil instead of crashing on r5['melee'] or r5['secondary'].
  8. Site 8 (app-ui.js proto 617, killfeed): file 0x0bdd0f1..0x0bdd119 (40 B).
     Guards up[1]['feedWep']['melee'] when feedWep is nil/false, jumping to
     0x0bdd375 instead of throwing TypeError reading 'melee'.
  9. Site 9 (app-ui.js proto 619, showWeaponMel #1): file 0x0bde003..0x0bde053
     (80 B). Caches up[0]['key'] in r7 and inserts JUMPIFNOT r3 -> 0x0bde0d3
     before Game.weaponConfig[key(r2)]['melee'].
 10. Site 10 (app-ui.js proto 619, showWeaponMel #2): file 0x0bde167..0x0bde1af
     (72 B). Inserts JUMPIFNOT r5 -> 0x0bde1af before
     Game.weaponConfig[key(r2)]['melee'].
 11. Site 11 (app-ui.js proto 827, weapon mesh loop #1):
     file 0x0c02f24..0x0c02f6c (72 B). Reuses up[1] in r9 (updating OP1B r7 aux
     to r9) to insert JUMPIFNOT r4 -> 0x0c03150 before r4['melee'].
 12. Site 12 (app-ui.js proto 827, weapon mesh loop #2):
     file 0x0c0328c..0x0c032a4 (24 B). Drops duplicate LOADNIL r10 to insert
     JUMPIFNOT r4 -> 0x0c032e4 before r4['melee'].
 13. Site 13 (app-ui.js proto 827, weapon mesh loop #3):
     file 0x0c035ec..0x0c03604 (24 B). Drops duplicate LOADNIL r8 to insert
     JUMPIFNOT r7 -> 0x0c03644 before r7['melee'].
 14. Site 14 (chunk @ 0x0f610af proto 10, HUD ammo):
     file 0x0f66cbb..0x0f66ceb (48 B). Inserts JUMPIFNOT r15 -> 0x0f66ce7
     before r1['weapon']['melee'] so nil weapon displays 0 instead of throwing.
 15. Site 15 (pickup chunk @ 0x12a537a proto 68, pickup icon):
     file 0x12b62d8..0x12b6324 (76 B). Inserts JUMPIFNOT r21 -> 0x12b6324
     before r2['weaponConfig'][key(up[17]['pickup'])]['melee'].

All fifteen patches are zero-size-change: WASM file size (22,238,225 B), data
segment sizes, chunk lengths, and all section headers remain unchanged.
Does NOT modify live/ or hardlinked copies: writes atomically via temp file +
os.replace().
"""

from __future__ import annotations

import argparse
import hashlib
import os
import shutil
import struct
import subprocess
import sys
import tempfile
from pathlib import Path

# Segment 919 (jsrt/handlers):
BC_BASE = 0xD04D66 + 0x1833 + 0x13E6  # 0xd0797f

# client-rust/tools/ui-compile/gen/app-ui.js:
APP_UI_BC_BASE = 0xB79BBA

# Gun Game onKill chunk (0xe6a9a1, len 0xd10):
GUNGAME_BC_BASE = 0xE6AC28

# Mobile/HUD weapon layout chunk (0x1291ea6, len 0x2413):
MOBILE_HUD_BC_BASE = 0x129220F

UNPATCHED_SHA256 = "7257fffe446c309aec755f6a0b7140270edbcecad66cfdd548187886a03cdda0"

# --- Site 1: jsrt/handlers proto 0 (killPlayer), bc+0x0af6..0x0b9a ---
S1_BC_START = 0x0AF6
S1_BC_END = 0x0B9A
S1_FILE_START = BC_BASE + S1_BC_START  # 0xd08475
S1_FILE_END = BC_BASE + S1_BC_END      # 0xd08519
S1_LEN = S1_BC_END - S1_BC_START       # 164 bytes

S1_ORIG_PREFIX = bytes.fromhex("091b03000f1c191253000000151b02021a1b4c00")
S1_ORIG_TAIL = bytes.fromhex("17000300041c000017000100")
S1_GUARD = bytes.fromhex("1a199000")  # JUMPIFNOT r25 -> 0x0d3a
S1_PATCHED_PREFIX = S1_GUARD + bytes.fromhex("091b03000f1c191253000000151b02021a1b4b00")
S1_BEFORE_CTX = bytes.fromhex("17009100")
S1_AFTER_CTX = bytes.fromhex("041c0000")
S1_FIXUPS = [
    (0x0B06 - S1_BC_START, bytes.fromhex("1a1b4c00"), bytes.fromhex("1a1b4b00"), "JUMPIFNOT r27 -> 0x0c3a"),
    (0x0B6E - S1_BC_START, bytes.fromhex("1a1d0a00"), bytes.fromhex("1a1d0800"), "JUMPIFNOT r29 -> 0x0b96"),
    (0x0B8E - S1_BC_START, bytes.fromhex("17000300"), bytes.fromhex("17000200"), "JUMP -> 0x0b9e"),
]

# --- Site 2: jsrt/handlers killedBy proto, bc+0x3076..0x309a ---
S2_BC_START = 0x3076
S2_BC_END = 0x309A
S2_FILE_START = BC_BASE + S2_BC_START  # 0xd0a9f5
S2_FILE_END = BC_BASE + S2_BC_END      # 0xd0aa19
S2_ORIG = bytes.fromhex(
    "09220100"
    "0f231e1223000000"
    "15220202"
    "1a220200"
    "06210300"
    "17000200"
    "0f211e1223000000"
)
S2_PATCHED = bytes.fromhex(
    "1a1e5b00"
    "09220100"
    "0f231e1223000000"
    "15220202"
    "1a220200"
    "06210300"
    "17000100"
    "03210000"
)
S2_BEFORE_CTX = bytes.fromhex("03200000")
S2_AFTER_CTX = bytes.fromhex("09230100")

# --- Site 3: jsrt/handlers killedBy proto, bc+0x302a..0x3052 ---
S3_BC_START = 0x302A
S3_BC_END = 0x3052
S3_FILE_START = BC_BASE + S3_BC_START  # 0xd0a9a9
S3_FILE_END = BC_BASE + S3_BC_END      # 0xd0a9d1
S3_ORIG = bytes.fromhex(
    "1a200300"
    "0f1f1b5a21000000"
    "17000200"
    "0f1f1e5a21000000"
    "09210100"
    "06221b00"
    "15210202"
    "1a210800"
)
S3_PATCHED = bytes.fromhex(
    "1a200300"
    "0f1f1b5a21000000"
    "17000500"
    "1a1e0300"
    "0f1f1e5a21000000"
    "17000100"
    "031f0000"
    "1a200800"
)
S3_BEFORE_CTX = bytes.fromhex("15200202")
S3_AFTER_CTX = bytes.fromhex("09210700")

# --- Site 4: app-ui.js death-ui icon proto, bc+0x53f1e..0x53f4a ---
S4_BC_START = 0x53F1E
S4_BC_END = 0x53F4A
S4_FILE_START = APP_UI_BC_BASE + S4_BC_START  # 0xbcdad8
S4_FILE_END = APP_UI_BC_BASE + S4_BC_END      # 0xbcdb04
S4_ORIG = bytes.fromhex(
    "09080100"
    "0f08087503000000"
    "0f09041204000000"
    "15080202"
    "1a080200"
    "06070300"
    "17000200"
    "0f07041204000000"
)
S4_PATCHED = bytes.fromhex(
    "1a049600"
    "09080100"
    "0f08087503000000"
    "0f09041204000000"
    "15080202"
    "1a080200"
    "06070300"
    "17000100"
    "03070000"
)
S4_BEFORE_CTX = bytes.fromhex("0d040708")
S4_AFTER_CTX = bytes.fromhex("4d070e00")

# --- Site 5: app-ui.js killedBy proto, bc+0x54b36..0x54b62 ---
S5_BC_START = 0x54B36
S5_BC_END = 0x54B62
S5_FILE_START = APP_UI_BC_BASE + S5_BC_START  # 0xbce6f0
S5_FILE_END = APP_UI_BC_BASE + S5_BC_END      # 0xbce71c
S5_ORIG = bytes.fromhex(
    "091a0100"
    "0f1a1a7513000000"
    "0f1b141230000000"
    "151a0202"
    "1a1a0200"
    "06190400"
    "17000200"
    "0f19141230000000"
)
S5_PATCHED = bytes.fromhex(
    "1a14e700"
    "091a0100"
    "0f1a1a7513000000"
    "0f1b141230000000"
    "151a0202"
    "1a1a0200"
    "06190400"
    "17000100"
    "03190000"
)
S5_BEFORE_CTX = bytes.fromhex("03160000")
S5_AFTER_CTX = bytes.fromhex("4d190e00")

# --- Site 6: Gun Game onKill chunk (0xe6a9a1), bc+0x057e..0x05da ---
S6_BC_START = 0x057E
S6_BC_END = 0x05DA
S6_FILE_START = GUNGAME_BC_BASE + S6_BC_START  # 0xe6b1a6
S6_FILE_END = GUNGAME_BC_BASE + S6_BC_END      # 0xe6b202
S6_ORIG = bytes.fromhex(
    "4d0b090000000000"  # 057e: guard r11 -> 0x05a6
    "0f0b05e306000000"  # 0586: r11 = r5['wId']
    "090c0000"          # 058e: r12 = up[0]
    "1b0b04000c000000"  # 0592: guard r11 -> 0x05a6
    "0f0a05e306000000"  # 059a: r10 = r5['wId'] (duplicate!)
    "17000900"          # 05a2: JUMP -> 0x05ca (+9)
    "0f0b04f607000000"  # 05a6: r11 = r4['loadout']
    "090c0100"          # 05ae: r12 = up[1]
    "0f0c0c4a05000000"  # 05b2: r12 = r12['key']
    "0f0d046c08000000"  # 05ba: r13 = r4['loadoutIndex']
    "150c0202"          # 05c2: CALL r12 nargs=2 nret=2
    "0d0a0b0c"          # 05c6: r10 = r11[r12]
    "15090202"          # 05ca: CALL r9 nargs=2 nret=2
    "0d070809"          # 05ce: r7 = r8[r9]
    "0f07071209000000"  # 05d2: r7 = r7['melee']
)
S6_PATCHED = bytes.fromhex(
    "4d0b080000000000"  # 057e: guard r11 -> 0x05a2 (was 0x05a6)
    "0f0b05e306000000"  # 0586: r11 = r5['wId']
    "090c0000"          # 058e: r12 = up[0]
    "1b0b03000c000000"  # 0592: guard r11 -> 0x05a2 (was 0x05a6)
    "060a0b00"          # 059a: MOVE r10 = r11 (saves 4 B)
    "17000900"          # 059e: JUMP -> 0x05c6 (+9)
    "0f0b04f607000000"  # 05a2: r11 = r4['loadout']
    "090c0100"          # 05aa: r12 = up[1]
    "0f0c0c4a05000000"  # 05ae: r12 = r12['key']
    "0f0d046c08000000"  # 05b6: r13 = r4['loadoutIndex']
    "150c0202"          # 05be: CALL r12 nargs=2 nret=2
    "0d0a0b0c"          # 05c2: r10 = r11[r12]
    "15090202"          # 05c6: CALL r9 nargs=2 nret=2
    "0d070809"          # 05ca: r7 = r8[r9]
    "1a070200"          # 05ce: JUMPIFNOT r7 -> 0x05da (+2, skip r7['melee'])
    "0f07071209000000"  # 05d2: r7 = r7['melee']
)
S6_BEFORE_CTX = bytes.fromhex("06000000")  # aux of 0576: r11 = r5['wId']
S6_AFTER_CTX = bytes.fromhex("4d072400")   # 05da: guard r7

# --- Site 7: Mobile/HUD layout chunk (0x1291ea6), bc+0x15b1..0x1619 ---
S7_BC_START = 0x15B1
S7_BC_END = 0x1619
S7_FILE_START = MOBILE_HUD_BC_BASE + S7_BC_START  # 0x12937c0
S7_FILE_END = MOBILE_HUD_BC_BASE + S7_BC_END      # 0x1293828
S7_ORIG = bytes.fromhex(
    "09080200"          # 15b1: r8 = up[2]
    "0f08087509000000"  # 15b5: r8 = r8['T']
    "0f0905120a000000"  # 15bd: r9 = r5['melee']
    "15080202"          # 15c5: CALL r8 nargs=2 nret=2
    "19080600"          # 15c9: JUMPIF r8 -> 0x15e5 (+6)
    "09080200"          # 15cd: r8 = up[2]
    "0f08087509000000"  # 15d1: r8 = r8['T']
    "0f09051f0b000000"  # 15d9: r9 = r5['secondary']
    "15080202"          # 15e1: CALL r8 nargs=2 nret=2
    "32060800"          # 15e5: r6 = toBool(r8)
    "09080200"          # 15e9: r8 = up[2]
    "0f08087509000000"  # 15ed: r8 = r8['T']
    "0f09031f0b000000"  # 15f5: r9 = r3['secondary']
    "15080202"          # 15fd: CALL r8 nargs=2 nret=2
    "1a080300"          # 1601: JUMPIFNOT r8 -> 0x1611 (+3)
    "0f07031f0b000000"  # 1605: r7 = r3['secondary']
    "17000200"          # 160d: JUMP -> 0x1619 (+2)
    "0f07051f0b000000"  # 1611: r7 = r5['secondary']
)
S7_PATCHED = bytes.fromhex(
    "1a055900"          # 15b1: JUMPIFNOT r5 -> 0x1719 (+89, 'HAS_PRIMARY_OR_SECONDARY')
    "090a0200"          # 15b5: r10 = up[2]
    "0f0a0a7509000000"  # 15b9: r10 = r10['T'] (cached)
    "06080a00"          # 15c1: r8 = r10
    "0f0905120a000000"  # 15c5: r9 = r5['melee']
    "15080202"          # 15cd: CALL r8 nargs=2 nret=2
    "19080400"          # 15d1: JUMPIF r8 -> 0x15e5 (+4)
    "06080a00"          # 15d5: r8 = r10
    "0f09051f0b000000"  # 15d9: r9 = r5['secondary']
    "15080202"          # 15e1: CALL r8 nargs=2 nret=2
    "32060800"          # 15e5: r6 = toBool(r8)
    "06080a00"          # 15e9: r8 = r10
    "0f09031f0b000000"  # 15ed: r9 = r3['secondary']
    "15080202"          # 15f5: CALL r8 nargs=2 nret=2
    "1a080300"          # 15f9: JUMPIFNOT r8 -> 0x1609 (+3)
    "0f07031f0b000000"  # 15fd: r7 = r3['secondary']
    "17000400"          # 1605: JUMP -> 0x1619 (+4)
    "0f07051f0b000000"  # 1609: r7 = r5['secondary']
    "17000100"          # 1611: JUMP -> 0x1619 (+1)
    "00000000"          # 1615: NOP
)
S7_BEFORE_CTX = bytes.fromhex("0d050809")  # 15ad: r5 = r8[r9]
S7_AFTER_CTX = bytes.fromhex("4d042300")   # 1619: guard r4

# --- Site 8: app-ui.js proto 617 (killfeed), file 0x0bdd0f1..0x0bdd119 ---
S8_FILE_START = 0x0BDD0F1
S8_FILE_END = 0x0BDD119
S8_ORIG = bytes.fromhex(
    "090d0000"          # GETUPVAL r13 = up[0]
    "0f0d0d7519000000"  # GETTABLEKS r13 = r13['T']
    "090e0100"          # GETUPVAL r14 = up[1]
    "0f0e0e6940000000"  # GETTABLEKS r14 = r14['feedWep']
    "0f0e0e124e000000"  # GETTABLEKS r14 = r14['melee']
    "150d0202"          # CALL r13 2 2
    "1a0d9700"          # JUMPIFNOT r13 -> 0x0bdd375 (+151)
)
S8_PATCHED = bytes.fromhex(
    "090e0100"          # 0bdd0f1: GETUPVAL r14 = up[1]
    "0f0e0e6940000000"  # 0bdd0f5: GETTABLEKS r14 = r14['feedWep']
    "1a0e9d00"          # 0bdd0fd: JUMPIFNOT r14 -> 0x0bdd375 (+157)
    "0f0e0e124e000000"  # 0bdd101: GETTABLEKS r14 = r14['melee']
    "1a0e9a00"          # 0bdd109: JUMPIFNOT r14 -> 0x0bdd375 (+154)
    "00000000"          # 0bdd10d: NOP
    "00000000"          # 0bdd111: NOP
    "00000000"          # 0bdd115: NOP
)
S8_BEFORE_CTX = bytes.fromhex("1700ee00")
S8_AFTER_CTX = bytes.fromhex("090d0100")

# --- Site 9: app-ui.js proto 619 (showWeaponMel #1), file 0x0bde003..0x0bde053 ---
S9_FILE_START = 0x0BDE003
S9_FILE_END = 0x0BDE053
S9_ORIG = bytes.fromhex(
    "09040000"          # GETUPVAL r4 = up[0]
    "0f04044a01000000"  # GETTABLEKS r4 = r4['key']
    "0f05016c02000000"  # GETTABLEKS r5 = r1['loadoutIndex']
    "15040202"          # CALL r4 2 2
    "0d020304"          # GETTABLE r2 = r3[r4]
    "09040100"          # GETUPVAL r4 = up[1]
    "0f0404bd03000000"  # GETTABLEKS r4 = r4['Game']
    "0f0404cb04000000"  # GETTABLEKS r4 = r4['weaponConfig']
    "09050000"          # GETUPVAL r5 = up[0]
    "0f05054a01000000"  # GETTABLEKS r5 = r5['key']
    "06060200"          # MOVE r6 = r2
    "15050202"          # CALL r5 2 2
    "0d030405"          # GETTABLE r3 = r4[r5]
    "0f03031205000000"  # GETTABLEKS r3 = r3['melee']
)
S9_PATCHED = bytes.fromhex(
    "09070000"          # 0bde003: GETUPVAL r7 = up[0]
    "0f07074a01000000"  # 0bde007: GETTABLEKS r7 = r7['key'] (cached)
    "06040700"          # 0bde00f: MOVE r4 = r7
    "0f05016c02000000"  # 0bde013: GETTABLEKS r5 = r1['loadoutIndex']
    "15040202"          # 0bde01b: CALL r4 2 2
    "0d020304"          # 0bde01f: GETTABLE r2 = r3[r4]
    "09040100"          # 0bde023: GETUPVAL r4 = up[1]
    "0f0404bd03000000"  # 0bde027: GETTABLEKS r4 = r4['Game']
    "0f0404cb04000000"  # 0bde02f: GETTABLEKS r4 = r4['weaponConfig']
    "06050700"          # 0bde037: MOVE r5 = r7
    "06060200"          # 0bde03b: MOVE r6 = r2
    "15050202"          # 0bde03f: CALL r5 2 2
    "0d030405"          # 0bde043: GETTABLE r3 = r4[r5]
    "1a032200"          # 0bde047: JUMPIFNOT r3 -> 0x0bde0d3 (+34)
    "0f03031205000000"  # 0bde04b: GETTABLEKS r3 = r3['melee']
)
S9_BEFORE_CTX = bytes.fromhex("00000000")
S9_AFTER_CTX = bytes.fromhex("4d031f00")

# --- Site 10: app-ui.js proto 619 (showWeaponMel #2), file 0x0bde167..0x0bde1af ---
S10_FILE_START = 0x0BDE167
S10_FILE_END = 0x0BDE1AF
S10_ORIG = bytes.fromhex(
    "09040000"          # GETUPVAL r4 = up[0]
    "0f0404750a000000"  # GETTABLEKS r4 = r4['T']
    "09060100"          # GETUPVAL r6 = up[1]
    "0f0606bd03000000"  # GETTABLEKS r6 = r6['Game']
    "0f0606cb04000000"  # GETTABLEKS r6 = r6['weaponConfig']
    "09070000"          # GETUPVAL r7 = up[0]
    "0f07074a01000000"  # GETTABLEKS r7 = r7['key']
    "06080200"          # MOVE r8 = r2
    "15070202"          # CALL r7 2 2
    "0d050607"          # GETTABLE r5 = r6[r7]
    "0f05051205000000"  # GETTABLEKS r5 = r5['melee']
    "15040202"          # CALL r4 2 2
    "19042400"          # JUMPIF r4 -> 0x0bde23f (+36)
)
S10_PATCHED = bytes.fromhex(
    "09060100"          # 0bde167: GETUPVAL r6 = up[1]
    "0f0606bd03000000"  # 0bde16b: GETTABLEKS r6 = r6['Game']
    "0f0606cb04000000"  # 0bde173: GETTABLEKS r6 = r6['weaponConfig']
    "09070000"          # 0bde17b: GETUPVAL r7 = up[0]
    "0f07074a01000000"  # 0bde17f: GETTABLEKS r7 = r7['key']
    "06080200"          # 0bde187: MOVE r8 = r2
    "15070202"          # 0bde18b: CALL r7 2 2
    "0d050607"          # 0bde18f: GETTABLE r5 = r6[r7]
    "1a050600"          # 0bde193: JUMPIFNOT r5 -> 0x0bde1af (+6)
    "0f05051205000000"  # 0bde197: GETTABLEKS r5 = r5['melee']
    "19052700"          # 0bde19f: JUMPIF r5 -> 0x0bde23f (+39)
    "00000000"          # 0bde1a3: NOP
    "00000000"          # 0bde1a7: NOP
    "00000000"          # 0bde1ab: NOP
)
S10_BEFORE_CTX = bytes.fromhex("16000100")
S10_AFTER_CTX = bytes.fromhex("09040000")

# --- Site 11: app-ui.js proto 827 (weapon mesh loop #1), file 0x0c02f24..0x0c02f6c ---
S11_FILE_START = 0x0C02F24
S11_FILE_END = 0x0C02F6C
S11_ORIG = bytes.fromhex(
    "09080100"          # 0c02f24: GETUPVAL r8 = up[1]
    "1b079c0008000000"  # 0c02f28: OP1B r7 -> 0x0c0319c aux=8
    "0f0804120a000000"  # 0c02f30: GETTABLEKS r8 = r4['melee']
    "4d08850000000000"  # 0c02f38: GUARD_4d r8 -> 0x0c03150 (+133)
    "4e08830000000000"  # 0c02f40: GUARD_4e r8 -> 0x0c03150 (+131)
    "4f08810001000000"  # 0c02f48: GUARD_4f r8 -> 0x0c03150 (+129)
    "50087f0002000000"  # 0c02f50: GUARD_50 r8 -> 0x0c03150 (+127)
    "1e087d0008000000"  # 0c02f58: OP_1e r8 -> 0x0c03150 (+125) aux=8
    "09090100"          # 0c02f60: GETUPVAL r9 = up[1]
    "1b087a0009000000"  # 0c02f64: OP1B r8 -> 0x0c03150 (+122) aux=9
)
S11_PATCHED = bytes.fromhex(
    "09090100"          # 0c02f24: GETUPVAL r9 = up[1] (reused by OP1B r7 and OP1B r8)
    "1b079c0009000000"  # 0c02f28: OP1B r7 -> 0x0c0319c (+156) aux=9
    "1a048700"          # 0c02f30: JUMPIFNOT r4 -> 0x0c03150 (+135)
    "0f0804120a000000"  # 0c02f34: GETTABLEKS r8 = r4['melee']
    "4d08840000000000"  # 0c02f3c: GUARD_4d r8 -> 0x0c03150 (+132)
    "4e08820000000000"  # 0c02f44: GUARD_4e r8 -> 0x0c03150 (+130)
    "4f08800001000000"  # 0c02f4c: GUARD_4f r8 -> 0x0c03150 (+128)
    "50087e0002000000"  # 0c02f54: GUARD_50 r8 -> 0x0c03150 (+126)
    "1e087c0008000000"  # 0c02f5c: OP_1e r8 -> 0x0c03150 (+124) aux=8
    "1b087a0009000000"  # 0c02f64: OP1B r8 -> 0x0c03150 (+122) aux=9
)
S11_BEFORE_CTX = bytes.fromhex("07000000")
S11_AFTER_CTX = bytes.fromhex("090a0000")

# --- Site 12: app-ui.js proto 827 (weapon mesh loop #2), file 0x0c0328c..0x0c032a4 ---
S12_FILE_START = 0x0C0328C
S12_FILE_END = 0x0C032A4
S12_ORIG = bytes.fromhex(
    "0f0904120a000000"  # 0c0328c: GETTABLEKS r9 = r4['melee']
    "030a0000"          # 0c03294: LOADNIL r10
    "4d09120000000000"  # 0c03298: GUARD_4d r9 -> 0x0c032e4 (+18)
    "030a0000"          # 0c032a0: LOADNIL r10 (duplicate)
)
S12_PATCHED = bytes.fromhex(
    "030a0000"          # 0c0328c: LOADNIL r10
    "1a041400"          # 0c03290: JUMPIFNOT r4 -> 0x0c032e4 (+20)
    "0f0904120a000000"  # 0c03294: GETTABLEKS r9 = r4['melee']
    "4d09110000000000"  # 0c0329c: GUARD_4d r9 -> 0x0c032e4 (+17)
)
S12_BEFORE_CTX = bytes.fromhex("19081700")
S12_AFTER_CTX = bytes.fromhex("4e090f00")

# --- Site 13: app-ui.js proto 827 (weapon mesh loop #3), file 0x0c035ec..0x0c03604 ---
S13_FILE_START = 0x0C035EC
S13_FILE_END = 0x0C03604
S13_ORIG = bytes.fromhex(
    "0f0707120a000000"  # 0c035ec: GETTABLEKS r7 = r7['melee']
    "03080000"          # 0c035f4: LOADNIL r8
    "4d07120000000000"  # 0c035f8: GUARD_4d r7 -> 0x0c03644 (+18)
    "03080000"          # 0c03600: LOADNIL r8 (duplicate)
)
S13_PATCHED = bytes.fromhex(
    "03080000"          # 0c035ec: LOADNIL r8
    "1a071400"          # 0c035f0: JUMPIFNOT r7 -> 0x0c03644 (+20)
    "0f0707120a000000"  # 0c035f4: GETTABLEKS r7 = r7['melee']
    "4d07110000000000"  # 0c035fc: GUARD_4d r7 -> 0x0c03644 (+17)
)
S13_BEFORE_CTX = bytes.fromhex("0d070809")
S13_AFTER_CTX = bytes.fromhex("4e070f00")

# --- Site 14: chunk @ 0x0f610af proto 10 (HUD ammo), file 0x0f66cbb..0x0f66ceb ---
S14_FILE_START = 0x0F66CBB
S14_FILE_END = 0x0F66CEB
S14_ORIG = bytes.fromhex(
    "090e0300"          # GETUPVAL r14 = up[3]
    "0f0e0e750d000000"  # GETTABLEKS r14 = r14['T']
    "0f0f01bf12000000"  # GETTABLEKS r15 = r1['weapon']
    "0f0f0f1213000000"  # GETTABLEKS r15 = r15['melee']
    "150e0202"          # CALL r14 2 2
    "1a0e0200"          # JUMPIFNOT r14 -> 0x0f66ce7 (+2)
    "050d1400"          # LOADK r13 '-'
    "17000100"          # JUMP -> 0x0f66ceb (+1)
    "040d0000"          # LOADN r13 0
)
S14_PATCHED = bytes.fromhex(
    "0f0f01bf12000000"  # 0f66cbb: GETTABLEKS r15 = r1['weapon']
    "1a0f0800"          # 0f66cc3: JUMPIFNOT r15 -> 0x0f66ce7 (+8)
    "0f0f0f1213000000"  # 0f66cc7: GETTABLEKS r15 = r15['melee']
    "1a0f0500"          # 0f66ccf: JUMPIFNOT r15 -> 0x0f66ce7 (+5)
    "050d1400"          # 0f66cd3: LOADK r13 '-'
    "17000400"          # 0f66cd7: JUMP -> 0x0f66ceb (+4)
    "00000000"          # 0f66cdb: NOP
    "00000000"          # 0f66cdf: NOP
    "00000000"          # 0f66ce3: NOP
    "040d0000"          # 0f66ce7: LOADN r13 0
)
S14_BEFORE_CTX = bytes.fromhex("0e000000")
S14_AFTER_CTX = bytes.fromhex("100d0cf0")

# --- Site 15: pickup chunk @ 0x12a537a proto 68, file 0x12b62d8..0x12b6324 ---
S15_FILE_START = 0x12B62D8
S15_FILE_END = 0x12B6324
S15_ORIG = bytes.fromhex(
    "09140000"          # GETUPVAL r20 = up[0]
    "0f14147515000000"  # GETTABLEKS r20 = r20['T']
    "0f1602cb00010000"  # GETTABLEKS r22 = r2['weaponConfig']
    "09170000"          # GETUPVAL r23 = up[0]
    "0f17174a2c000000"  # GETTABLEKS r23 = r23['key']
    "09181100"          # GETUPVAL r24 = up[17]
    "0f18181cfd000000"  # GETTABLEKS r24 = r24['pickup']
    "15170202"          # CALL r23 2 2
    "0d151617"          # GETTABLE r21 = r22[r23]
    "0f15151201010000"  # GETTABLEKS r21 = r21['melee']
    "15140202"          # CALL r20 2 2
    "1a140200"          # JUMPIFNOT r20 -> 0x12b6324 (+2)
    "05130201"          # LOADK r19 '/textures/melee/icon_0'
    "17001200"          # JUMP -> 0x12b636c (+18)
)
S15_PATCHED = bytes.fromhex(
    "0f1602cb00010000"  # 12b62d8: GETTABLEKS r22 = r2['weaponConfig']
    "09170000"          # 12b62e0: GETUPVAL r23 = up[0]
    "0f17174a2c000000"  # 12b62e4: GETTABLEKS r23 = r23['key']
    "09181100"          # 12b62ec: GETUPVAL r24 = up[17]
    "0f18181cfd000000"  # 12b62f0: GETTABLEKS r24 = r24['pickup']
    "15170202"          # 12b62f8: CALL r23 2 2
    "0d151617"          # 12b62fc: GETTABLE r21 = r22[r23]
    "1a150800"          # 12b6300: JUMPIFNOT r21 -> 0x12b6324 (+8)
    "0f15151201010000"  # 12b6304: GETTABLEKS r21 = r21['melee']
    "1a150500"          # 12b630c: JUMPIFNOT r21 -> 0x12b6324 (+5)
    "05130201"          # 12b6310: LOADK r19 '/textures/melee/icon_0'
    "17001500"          # 12b6314: JUMP -> 0x12b636c (+21)
    "00000000"          # 12b6318: NOP
    "00000000"          # 12b631c: NOP
    "00000000"          # 12b6320: NOP
)
S15_BEFORE_CTX = bytes.fromhex("4e000000")
S15_AFTER_CTX = bytes.fromhex("05140301")

# Sanity checks on exact byte lengths and jump math
assert len(S2_ORIG) == len(S2_PATCHED) == S2_BC_END - S2_BC_START
assert len(S3_ORIG) == len(S3_PATCHED) == S3_BC_END - S3_BC_START
assert len(S4_ORIG) == len(S4_PATCHED) == S4_BC_END - S4_BC_START
assert len(S5_ORIG) == len(S5_PATCHED) == S5_BC_END - S5_BC_START
assert len(S6_ORIG) == len(S6_PATCHED) == S6_BC_END - S6_BC_START
assert len(S7_ORIG) == len(S7_PATCHED) == S7_BC_END - S7_BC_START
assert S2_BC_START + 4 + struct.unpack_from("<h", S2_PATCHED, 2)[0] * 4 == 0x31E6
assert 0x3036 + 4 + struct.unpack_from("<h", S3_PATCHED, 14)[0] * 4 == 0x304E
assert 0x303A + 4 + struct.unpack_from("<h", S3_PATCHED, 18)[0] * 4 == 0x304A
assert 0x3046 + 4 + struct.unpack_from("<h", S3_PATCHED, 30)[0] * 4 == 0x304E
assert 0x304E + 4 + struct.unpack_from("<h", S3_PATCHED, 38)[0] * 4 == 0x3072
assert S4_BC_START + 4 + struct.unpack_from("<h", S4_PATCHED, 2)[0] * 4 == 0x5417A
assert S5_BC_START + 4 + struct.unpack_from("<h", S5_PATCHED, 2)[0] * 4 == 0x54ED6
assert 0x057E + 4 + struct.unpack_from("<h", S6_PATCHED, 2)[0] * 4 == 0x05A2
assert 0x0592 + 4 + struct.unpack_from("<h", S6_PATCHED, 22)[0] * 4 == 0x05A2
assert 0x059E + 4 + struct.unpack_from("<h", S6_PATCHED, 34)[0] * 4 == 0x05C6
assert 0x05CE + 4 + struct.unpack_from("<h", S6_PATCHED, 82)[0] * 4 == 0x05DA
assert S7_BC_START + 4 + struct.unpack_from("<h", S7_PATCHED, 2)[0] * 4 == 0x1719
assert 0x15D1 + 4 + struct.unpack_from("<h", S7_PATCHED, 34)[0] * 4 == 0x15E5
assert 0x15F9 + 4 + struct.unpack_from("<h", S7_PATCHED, 74)[0] * 4 == 0x1609
assert 0x1605 + 4 + struct.unpack_from("<h", S7_PATCHED, 86)[0] * 4 == 0x1619
assert len(S8_ORIG) == len(S8_PATCHED) == S8_FILE_END - S8_FILE_START
assert len(S9_ORIG) == len(S9_PATCHED) == S9_FILE_END - S9_FILE_START
assert len(S10_ORIG) == len(S10_PATCHED) == S10_FILE_END - S10_FILE_START
assert len(S11_ORIG) == len(S11_PATCHED) == S11_FILE_END - S11_FILE_START
assert len(S12_ORIG) == len(S12_PATCHED) == S12_FILE_END - S12_FILE_START
assert len(S13_ORIG) == len(S13_PATCHED) == S13_FILE_END - S13_FILE_START
assert len(S14_ORIG) == len(S14_PATCHED) == S14_FILE_END - S14_FILE_START
assert len(S15_ORIG) == len(S15_PATCHED) == S15_FILE_END - S15_FILE_START
assert 0x0BDD0FD + 4 + struct.unpack_from("<h", S8_PATCHED, 14)[0] * 4 == 0x0BDD375
assert 0x0BDD109 + 4 + struct.unpack_from("<h", S8_PATCHED, 26)[0] * 4 == 0x0BDD375
assert 0x0BDE047 + 4 + struct.unpack_from("<h", S9_PATCHED, 70)[0] * 4 == 0x0BDE0D3
assert 0x0BDE193 + 4 + struct.unpack_from("<h", S10_PATCHED, 46)[0] * 4 == 0x0BDE1AF
assert 0x0BDE19F + 4 + struct.unpack_from("<h", S10_PATCHED, 58)[0] * 4 == 0x0BDE23F
assert 0x0C02F28 + 4 + struct.unpack_from("<h", S11_PATCHED, 6)[0] * 4 == 0x0C0319C
assert 0x0C02F30 + 4 + struct.unpack_from("<h", S11_PATCHED, 14)[0] * 4 == 0x0C03150
assert 0x0C02F3C + 4 + struct.unpack_from("<h", S11_PATCHED, 26)[0] * 4 == 0x0C03150
assert 0x0C02F44 + 4 + struct.unpack_from("<h", S11_PATCHED, 34)[0] * 4 == 0x0C03150
assert 0x0C02F4C + 4 + struct.unpack_from("<h", S11_PATCHED, 42)[0] * 4 == 0x0C03150
assert 0x0C02F54 + 4 + struct.unpack_from("<h", S11_PATCHED, 50)[0] * 4 == 0x0C03150
assert 0x0C02F5C + 4 + struct.unpack_from("<h", S11_PATCHED, 58)[0] * 4 == 0x0C03150
assert 0x0C02F64 + 4 + struct.unpack_from("<h", S11_PATCHED, 66)[0] * 4 == 0x0C03150
assert 0x0C03290 + 4 + struct.unpack_from("<h", S12_PATCHED, 6)[0] * 4 == 0x0C032E4
assert 0x0C0329C + 4 + struct.unpack_from("<h", S12_PATCHED, 18)[0] * 4 == 0x0C032E4
assert 0x0C035F0 + 4 + struct.unpack_from("<h", S13_PATCHED, 6)[0] * 4 == 0x0C03644
assert 0x0C035FC + 4 + struct.unpack_from("<h", S13_PATCHED, 18)[0] * 4 == 0x0C03644
assert 0x0F66CC3 + 4 + struct.unpack_from("<h", S14_PATCHED, 10)[0] * 4 == 0x0F66CE7
assert 0x0F66CCF + 4 + struct.unpack_from("<h", S14_PATCHED, 22)[0] * 4 == 0x0F66CE7
assert 0x0F66CD7 + 4 + struct.unpack_from("<h", S14_PATCHED, 30)[0] * 4 == 0x0F66CEB
assert 0x12B6300 + 4 + struct.unpack_from("<h", S15_PATCHED, 42)[0] * 4 == 0x12B6324
assert 0x12B630C + 4 + struct.unpack_from("<h", S15_PATCHED, 54)[0] * 4 == 0x12B6324
assert 0x12B6314 + 4 + struct.unpack_from("<h", S15_PATCHED, 62)[0] * 4 == 0x12B636C

SIMPLE_SITES = [
    ("site2", S2_FILE_START, S2_FILE_END, S2_ORIG, S2_PATCHED, S2_BEFORE_CTX, S2_AFTER_CTX),
    ("site3", S3_FILE_START, S3_FILE_END, S3_ORIG, S3_PATCHED, S3_BEFORE_CTX, S3_AFTER_CTX),
    ("site4", S4_FILE_START, S4_FILE_END, S4_ORIG, S4_PATCHED, S4_BEFORE_CTX, S4_AFTER_CTX),
    ("site5", S5_FILE_START, S5_FILE_END, S5_ORIG, S5_PATCHED, S5_BEFORE_CTX, S5_AFTER_CTX),
    ("site6", S6_FILE_START, S6_FILE_END, S6_ORIG, S6_PATCHED, S6_BEFORE_CTX, S6_AFTER_CTX),
    ("site7", S7_FILE_START, S7_FILE_END, S7_ORIG, S7_PATCHED, S7_BEFORE_CTX, S7_AFTER_CTX),
    ("site8", S8_FILE_START, S8_FILE_END, S8_ORIG, S8_PATCHED, S8_BEFORE_CTX, S8_AFTER_CTX),
    ("site9", S9_FILE_START, S9_FILE_END, S9_ORIG, S9_PATCHED, S9_BEFORE_CTX, S9_AFTER_CTX),
    ("site10", S10_FILE_START, S10_FILE_END, S10_ORIG, S10_PATCHED, S10_BEFORE_CTX, S10_AFTER_CTX),
    ("site11", S11_FILE_START, S11_FILE_END, S11_ORIG, S11_PATCHED, S11_BEFORE_CTX, S11_AFTER_CTX),
    ("site12", S12_FILE_START, S12_FILE_END, S12_ORIG, S12_PATCHED, S12_BEFORE_CTX, S12_AFTER_CTX),
    ("site13", S13_FILE_START, S13_FILE_END, S13_ORIG, S13_PATCHED, S13_BEFORE_CTX, S13_AFTER_CTX),
    ("site14", S14_FILE_START, S14_FILE_END, S14_ORIG, S14_PATCHED, S14_BEFORE_CTX, S14_AFTER_CTX),
    ("site15", S15_FILE_START, S15_FILE_END, S15_ORIG, S15_PATCHED, S15_BEFORE_CTX, S15_AFTER_CTX),
]


def sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def build_s1_patched(orig_slice: bytes) -> bytes:
    if len(orig_slice) != S1_LEN:
        raise ValueError(f"Site 1: expected {S1_LEN} bytes, got {len(orig_slice)}")
    if not orig_slice.startswith(S1_ORIG_PREFIX):
        raise ValueError("Site 1: original prefix mismatch at bc+0x0af6")
    if not orig_slice.endswith(S1_ORIG_TAIL):
        raise ValueError("Site 1: original tail mismatch at bc+0x0b8e..0x0b9a")

    moved = bytearray(orig_slice[: S1_LEN - 4])
    for rel, expected, replacement, desc in S1_FIXUPS:
        actual = bytes(moved[rel : rel + 4])
        if actual != expected:
            raise ValueError(f"Site 1 fixup mismatch for {desc} at +{hex(rel)}: {actual.hex()} != {expected.hex()}")
        moved[rel : rel + 4] = replacement

    off_guard = struct.unpack_from("<h", S1_GUARD, 2)[0]
    assert S1_BC_START + 4 + off_guard * 4 == 0x0D3A

    out = S1_GUARD + bytes(moved)
    assert len(out) == S1_LEN
    return out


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


def validate_wasm(path: Path) -> None:
    wasm_tools = shutil.which("wasm-tools")
    if not wasm_tools:
        print("warn: wasm-tools not found, skipping validation")
        return
    proc = subprocess.run(
        [wasm_tools, "validate", "--features", "all", str(path)],
        capture_output=True,
        text=True,
        check=False,
    )
    if proc.returncode != 0:
        raise RuntimeError(f"wasm-tools validate failed:\n{proc.stderr.strip()}")
    print(f"ok: wasm-tools validate passed for {path}")


def main() -> int:
    parser = argparse.ArgumentParser(description="Apply idempotent nil-guard patches (sites 1-15) to kr_app_bg WASM.")
    parser.add_argument("wasm_path", type=Path, help="Path to kr_app_bg WASM file (or copy to patch)")
    parser.add_argument("--backup", type=Path, default=None, help="Backup path for original bytes (default: <wasm_path>.orig)")
    parser.add_argument("--dry-run", action="store_true", help="Verify and report without writing files")
    parser.add_argument("--revert", action="store_true", help="Restore original bytes from --backup (or <wasm_path>.orig)")
    args = parser.parse_args()

    wasm_path: Path = args.wasm_path
    if not wasm_path.is_file():
        print(f"error: file not found: {wasm_path}", file=sys.stderr)
        return 1

    backup_path: Path = args.backup or wasm_path.with_name(wasm_path.name + ".orig")

    if args.revert:
        if not backup_path.is_file():
            print(f"error: backup not found: {backup_path}", file=sys.stderr)
            return 1
        orig = backup_path.read_bytes()
        orig_sha = sha256_bytes(orig)
        if not args.dry_run:
            atomic_write(wasm_path, orig)
        print(f"{'[dry-run] ' if args.dry_run else ''}reverted: {wasm_path} sha256={orig_sha} bytes={len(orig)}")
        return 0

    raw = wasm_path.read_bytes()
    before_sha = sha256_bytes(raw)

    # Verify context for all seven sites
    if raw[S1_FILE_START - 4 : S1_FILE_START] != S1_BEFORE_CTX or raw[S1_FILE_END : S1_FILE_END + 4] != S1_AFTER_CTX:
        print(f"error: site1 unexpected context around {hex(S1_FILE_START)}", file=sys.stderr)
        return 1
    for name, fstart, fend, _orig, _patched, bctx, actx in SIMPLE_SITES:
        if raw[fstart - 4 : fstart] != bctx or raw[fend : fend + 4] != actx:
            print(f"error: {name} unexpected context around {hex(fstart)}", file=sys.stderr)
            return 1

    patched = bytearray(raw)
    applied = []
    already = []

    s1_cur = raw[S1_FILE_START:S1_FILE_END]
    if s1_cur.startswith(S1_PATCHED_PREFIX):
        already.append("site1")
    else:
        patched[S1_FILE_START:S1_FILE_END] = build_s1_patched(s1_cur)
        applied.append(f"site1@{hex(S1_FILE_START)}..{hex(S1_FILE_END)}")

    for name, fstart, fend, orig_b, patched_b, _bctx, _actx in SIMPLE_SITES:
        cur = raw[fstart:fend]
        if cur == patched_b:
            already.append(name)
        elif cur == orig_b:
            patched[fstart:fend] = patched_b
            applied.append(f"{name}@{hex(fstart)}..{hex(fend)}")
        else:
            print(f"error: {name} unexpected bytes at {hex(fstart)}", file=sys.stderr)
            return 1

    if not applied:
        print(f"ok: already patched ({' + '.join(already)}) ({wasm_path}) sha256={before_sha} bytes={len(raw)}")
        return 0

    for name in already:
        print(f"ok: {name} already patched")

    patched_bytes = bytes(patched)
    after_sha = sha256_bytes(patched_bytes)
    assert len(patched_bytes) == len(raw)

    print(f"patch: {', '.join(applied)}")
    print(f"before: sha256={before_sha} bytes={len(raw)}")
    print(f"after:  sha256={after_sha} bytes={len(patched_bytes)}")
    print(f"backup: {backup_path}")

    if args.dry_run:
        print("[dry-run] no files written")
        return 0

    if not backup_path.exists():
        atomic_write(backup_path, raw)
        print(f"ok: wrote backup {backup_path}")
    else:
        print(f"ok: kept existing backup {backup_path}")

    atomic_write(wasm_path, patched_bytes)
    print(f"ok: wrote patched {wasm_path}")
    validate_wasm(wasm_path)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
