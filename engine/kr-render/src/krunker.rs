// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-render/src/krunker.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0xcc9c80 | source=crates/kr-render/src/krunker.rs:207 | blocks=531 | chunks=14
#[allow(dead_code)]
struct LocalsCC9C80 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i64,
    a6: i64,
    dest_mem: i64,
    mem: Vec<u8>,
    mem10: Vec<u8>,
    mem11: Vec<u8>,
    mem12: Vec<u8>,
    mem13: Vec<u8>,
    mem14: Vec<u8>,
    mem15: Vec<u8>,
    mem16: Vec<u8>,
    mem17: Vec<u8>,
    mem18: Vec<u8>,
    mem19: Vec<u8>,
    mem2: Vec<u8>,
    mem20: Vec<u8>,
    mem21: Vec<u8>,
    mem22: Vec<u8>,
    mem23: Vec<u8>,
    mem24: Vec<u8>,
    mem25: Vec<u8>,
    mem26: Vec<u8>,
    mem27: Vec<u8>,
    mem28: i64,
    mem29: Vec<u8>,
    mem3: Vec<u8>,
    mem30: Vec<u8>,
    mem31: Vec<u8>,
    mem32: Vec<u8>,
    mem33: Vec<u8>,
    mem34: Vec<u8>,
    mem35: Vec<u8>,
    mem36: Vec<u8>,
    mem37: Vec<u8>,
    mem38: Vec<u8>,
    mem39: Vec<u8>,
    mem4: Vec<u8>,
    mem40: Vec<u8>,
    mem41: Vec<u8>,
    mem42: Vec<u8>,
    mem43: Vec<u8>,
    mem44: Vec<u8>,
    mem45: Vec<u8>,
    mem46: Vec<u8>,
    mem47: Vec<u8>,
    mem48: Vec<u8>,
    mem49: Vec<u8>,
    mem5: Vec<u8>,
    mem50: Vec<u8>,
    mem51: Vec<u8>,
    mem52: Vec<u8>,
    mem6: Vec<u8>,
    mem7: Vec<u8>,
    mem8: Vec<u8>,
    mem9: Vec<u8>,
    v1: i128,
    v10: i64,
    v100: i64,
    v1000: i64,
    v1001: i64,
    v1002: i64,
    v1003: i64,
    v1004: i128,
    v1005: i64,
    v1006: i64,
    v1007: i64,
    v1008: i64,
    v101: i64,
    v1010: i128,
    v1011: i64,
    v1012: i128,
    v1013: i128,
    v1014: i64,
    v1015: i64,
    v1016: i128,
    v1017: i128,
    v1018: i128,
    v1019: i128,
    v102: i64,
    v1020: i64,
    v1021: i64,
    v1022: i64,
    v1023: i64,
    v1024: i64,
    v1025: i64,
    v1026: i64,
    v1027: i64,
    v1028: i64,
    v1029: i64,
    v103: i64,
    v1030: i64,
    v1031: i64,
    v1032: i64,
    v1033: i64,
    v1034: i64,
    v1035: i128,
    v1036: i128,
    v1037: i64,
    v1038: i128,
    v1039: i128,
    v104: i64,
    v1040: i64,
    v1041: i64,
    v1042: i64,
    v1043: i64,
    v1044: i64,
    v1045: i64,
    v1046: i64,
    v1047: i64,
    v1048: i64,
    v1049: i64,
    v105: i64,
    v1050: i64,
    v1051: i64,
    v1052: i64,
    v1053: u32,
    v1054: i64,
    v1055: i64,
    v1056: i8,
    v1057: i64,
    v1058: i128,
    v1059: i128,
    v106: i64,
    v1060: i64,
    v1061: i64,
    v1062: i64,
    v1063: i64,
    v1064: i64,
    v1065: i64,
    v1066: i64,
    v1067: u32,
    v1068: i64,
    v1069: i8,
    v107: i64,
    v1070: i64,
    v1071: i128,
    v1072: i128,
    v1073: i64,
    v1074: i64,
    v1075: i64,
    v1076: i64,
    v1077: i64,
    v1078: i64,
    v1079: i64,
    v108: i64,
    v1080: i64,
    v1081: i64,
    v1082: i64,
    v1083: i64,
    v1084: i128,
    v1085: i128,
    v1086: i64,
    v1087: i64,
    v1088: i64,
    v1089: i64,
    v109: i64,
    v1090: i64,
    v1091: i64,
    v1092: i64,
    v1093: i8,
    v1094: i64,
    v1095: i64,
    v1096: i64,
    v1098: i64,
    v1099: i64,
    v11: i64,
    v110: i64,
    v1100: i64,
    v1101: i64,
    v1102: i64,
    v1103: i64,
    v1104: i64,
    v1105: i64,
    v1106: i64,
    v1107: i64,
    v1108: i64,
    v1109: i64,
    v111: i64,
    v1110: i8,
    v1111: i64,
    v1112: i64,
    v1113: i64,
    v1114: i64,
    v1115: i128,
    v1116: i128,
    v1117: i64,
    v1118: i128,
    v1119: i128,
    v112: i128,
    v1120: i128,
    v1121: i128,
    v1122: i64,
    v1123: i128,
    v1124: i64,
    v1125: i64,
    v1126: i64,
    v1127: i64,
    v1128: i64,
    v1129: i64,
    v113: i64,
    v1130: i64,
    v1131: i64,
    v1132: i64,
    v1133: i64,
    v1134: i64,
    v1135: i64,
    v1136: i64,
    v1137: i64,
    v1138: i64,
    v1139: i64,
    v114: i64,
    v1140: i128,
    v1141: i128,
    v1142: i64,
    v1143: i64,
    v1144: i64,
    v1145: i64,
    v1146: i64,
    v1147: i64,
    v1148: i64,
    v1149: i64,
    v115: i64,
    v1150: i64,
    v1151: i64,
    v1152: i64,
    v1153: i128,
    v1154: i128,
    v1155: i128,
    v1156: i32,
    v1157: i64,
    v1158: i64,
    v1159: i64,
    v116: i8,
    v1160: i64,
    v1161: i64,
    v1162: i64,
    v1163: i64,
    v1164: i64,
    v1165: i128,
    v1166: i64,
    v1167: i128,
    v1168: i64,
    v1169: i128,
    v117: i64,
    v1170: i64,
    v1171: i128,
    v1172: i64,
    v1173: i64,
    v1174: i128,
    v1175: i64,
    v1176: i64,
    v1177: i64,
    v1178: i64,
    v1179: i64,
    v118: i64,
    v1180: i64,
    v1181: i64,
    v1182: i64,
    v1183: i64,
    v1184: i128,
    v1185: i64,
    v1186: i64,
    v1187: i64,
    v1188: i64,
    v1189: i128,
    v119: i64,
    v1190: i128,
    v1191: i64,
    v1192: i64,
    v1193: i64,
    v1194: i64,
    v1195: i64,
    v1196: i64,
    v1197: i64,
    v1198: i64,
    v1199: i64,
    v12: i64,
    v120: i64,
    v1200: u64,
    v1201: i64,
    v1202: i64,
    v1203: i64,
    v1204: i64,
    v1205: i64,
    v1206: i64,
    v1207: i64,
    v1208: i64,
    v1209: i64,
    v121: i128,
    v1210: u64,
    v1211: i64,
    v1212: i64,
    v1213: i64,
    v1214: i64,
    v1215: i64,
    v1216: i64,
    v1217: i64,
    v1218: i64,
    v1219: i64,
    v122: i128,
    v1220: i64,
    v1221: i8,
    v1222: i64,
    v1223: i64,
    v1224: i64,
    v1225: i64,
    v1226: i64,
    v1227: i64,
    v1228: i64,
    v1229: u32,
    v123: i64,
    v1230: i64,
    v1231: i64,
    v1232: i64,
    v1233: i8,
    v1234: i64,
    v1235: i64,
    v1236: i32,
    v1237: i64,
    v1238: i64,
    v1239: i64,
    v124: i64,
    v1240: i8,
    v125: i64,
    v126: i64,
    v127: i64,
    v128: i64,
    v129: i64,
    v13: i64,
    v130: i64,
    v131: i128,
    v132: i64,
    v133: i128,
    v134: i64,
    v135: i64,
    v136: i64,
    v137: i64,
    v138: i64,
    v139: i64,
    v14: i64,
    v140: i128,
    v141: i64,
    v142: i128,
    v143: i64,
    v144: i128,
    v145: i64,
    v146: i64,
    v147: i128,
    v148: i128,
    v149: i64,
    v15: i64,
    v150: i128,
    v151: i64,
    v152: i64,
    v153: i64,
    v154: i64,
    v155: i64,
    v156: i64,
    v157: i128,
    v158: i64,
    v159: i64,
    v16: i64,
    v160: i64,
    v161: i64,
    v162: i64,
    v163: i64,
    v164: i128,
    v165: i64,
    v166: i64,
    v167: i64,
    v168: i64,
    v169: i64,
    v17: i64,
    v170: i64,
    v171: i32,
    v172: i64,
    v173: i64,
    v174: i64,
    v175: i64,
    v176: i64,
    v177: i64,
    v178: i64,
    v179: i64,
    v18: i64,
    v180: i64,
    v181: i64,
    v182: i64,
    v183: i64,
    v184: i64,
    v185: i64,
    v186: i64,
    v187: i64,
    v188: i64,
    v189: i64,
    v19: i64,
    v190: i64,
    v191: i64,
    v192: i64,
    v193: i64,
    v194: i128,
    v195: i128,
    v196: i64,
    v197: i64,
    v198: i64,
    v199: i64,
    v2: i128,
    v20: i64,
    v200: i64,
    v201: i64,
    v202: i64,
    v203: i64,
    v204: u32,
    v205: i64,
    v206: i64,
    v207: i64,
    v208: i64,
    v209: i64,
    v21: i64,
    v210: i64,
    v211: i64,
    v212: i128,
    v213: i128,
    v214: i64,
    v215: i64,
    v216: i64,
    v217: i64,
    v218: i64,
    v219: i64,
    v22: i64,
    v220: i64,
    v221: i64,
    v222: i64,
    v223: i64,
    v224: i64,
    v225: i64,
    v226: i64,
    v227: i64,
    v228: i64,
    v229: i64,
    v23: i64,
    v230: i64,
    v231: i64,
    v232: i64,
    v233: i64,
    v234: i64,
    v235: i64,
    v236: i64,
    v237: i64,
    v238: i64,
    v239: i64,
    v24: i64,
    v240: i64,
    v241: i64,
    v242: i64,
    v243: i64,
    v244: i64,
    v245: i64,
    v246: i64,
    v247: i64,
    v248: i64,
    v249: i64,
    v25: i64,
    v250: i64,
    v251: i64,
    v252: i64,
    v253: i64,
    v254: i64,
    v255: i64,
    v256: i64,
    v257: i64,
    v258: i64,
    v259: i64,
    v26: i64,
    v260: i64,
    v261: i64,
    v262: i64,
    v263: i64,
    v264: i64,
    v265: i64,
    v266: i64,
    v267: i64,
    v268: i64,
    v269: i64,
    v27: i64,
    v270: i64,
    v271: i64,
    v272: i64,
    v273: i64,
    v274: i64,
    v275: i64,
    v276: i64,
    v277: i64,
    v278: i64,
    v279: i64,
    v28: i64,
    v280: i64,
    v281: i64,
    v282: i64,
    v283: i64,
    v284: i64,
    v285: i64,
    v286: i64,
    v287: i64,
    v288: i64,
    v289: i64,
    v29: i64,
    v290: i64,
    v291: i64,
    v292: i64,
    v293: i64,
    v294: i64,
    v295: i64,
    v296: i64,
    v297: i64,
    v298: i64,
    v299: i64,
    v3: i64,
    v30: i64,
    v300: i64,
    v301: i64,
    v302: i64,
    v303: i64,
    v304: i64,
    v305: i64,
    v306: i64,
    v307: i8,
    v308: i64,
    v309: i64,
    v31: i64,
    v310: i64,
    v311: i64,
    v312: i64,
    v313: i64,
    v314: i64,
    v315: i64,
    v316: i64,
    v317: i64,
    v318: i64,
    v319: i64,
    v32: i64,
    v320: i64,
    v321: i64,
    v322: i64,
    v323: i64,
    v324: i64,
    v325: i64,
    v326: i64,
    v327: i64,
    v328: i64,
    v329: i128,
    v33: i64,
    v330: i128,
    v331: i64,
    v332: i64,
    v333: i64,
    v334: i64,
    v335: i64,
    v336: i64,
    v337: i64,
    v338: i64,
    v339: i64,
    v34: i64,
    v340: i64,
    v341: i64,
    v342: i64,
    v343: i64,
    v344: i64,
    v345: i128,
    v346: i64,
    v347: i64,
    v348: i64,
    v349: i64,
    v35: i64,
    v350: i64,
    v351: i64,
    v352: i64,
    v353: i64,
    v354: i64,
    v355: i64,
    v356: i64,
    v357: i128,
    v358: i64,
    v359: i64,
    v36: i64,
    v360: i64,
    v361: i64,
    v362: i64,
    v363: i64,
    v364: i64,
    v365: i64,
    v366: i64,
    v367: i64,
    v368: i128,
    v369: i64,
    v37: i64,
    v370: i64,
    v371: i64,
    v372: i64,
    v373: i32,
    v374: i64,
    v375: i128,
    v376: i64,
    v377: i64,
    v378: i64,
    v379: i64,
    v38: i64,
    v380: i64,
    v381: i64,
    v382: i64,
    v383: i64,
    v384: i64,
    v385: i64,
    v386: i64,
    v387: i64,
    v388: i64,
    v389: i64,
    v39: i64,
    v390: i64,
    v391: i64,
    v392: i64,
    v393: i64,
    v394: i64,
    v395: i64,
    v396: i64,
    v397: i64,
    v398: i64,
    v399: i128,
    v4: i64,
    v40: i64,
    v400: i128,
    v401: i64,
    v402: i64,
    v403: i64,
    v404: i64,
    v405: i64,
    v406: i64,
    v407: i64,
    v408: i64,
    v409: i64,
    v41: i64,
    v410: i64,
    v411: i64,
    v412: i64,
    v413: i64,
    v414: i64,
    v415: i64,
    v416: i64,
    v417: i64,
    v418: i64,
    v419: i64,
    v42: i64,
    v420: i64,
    v421: i64,
    v422: i64,
    v423: i64,
    v424: i64,
    v425: i64,
    v426: i64,
    v427: i64,
    v428: i64,
    v429: i64,
    v43: i64,
    v430: i64,
    v431: i64,
    v432: i64,
    v433: i64,
    v434: i64,
    v435: i64,
    v436: i64,
    v437: i64,
    v438: i64,
    v439: i64,
    v44: i64,
    v440: i64,
    v441: i64,
    v442: i64,
    v443: i64,
    v444: i64,
    v445: i64,
    v446: i64,
    v447: i64,
    v448: i64,
    v449: i64,
    v45: i64,
    v450: i64,
    v451: i64,
    v452: i64,
    v453: i64,
    v454: i64,
    v455: i64,
    v456: i64,
    v457: i64,
    v458: i64,
    v459: i64,
    v46: i64,
    v460: i64,
    v461: i64,
    v462: i64,
    v463: i64,
    v464: i64,
    v465: i64,
    v466: i64,
    v467: i64,
    v468: i64,
    v469: i64,
    v47: i64,
    v470: i64,
    v471: i64,
    v472: i64,
    v473: i64,
    v474: i64,
    v475: i64,
    v476: i64,
    v477: i64,
    v478: i64,
    v479: i64,
    v48: i64,
    v480: i64,
    v481: i64,
    v482: i64,
    v483: i64,
    v484: i64,
    v485: i64,
    v486: i64,
    v487: i64,
    v488: i64,
    v489: i64,
    v49: i64,
    v490: i64,
    v491: i64,
    v492: i64,
    v493: i64,
    v494: i128,
    v495: i128,
    v496: i64,
    v497: i64,
    v498: i128,
    v499: i128,
    v5: i64,
    v50: i64,
    v500: i128,
    v501: i128,
    v502: i128,
    v503: i128,
    v504: i128,
    v505: i64,
    v506: i64,
    v507: i64,
    v508: i64,
    v509: i64,
    v51: i64,
    v510: i64,
    v511: i64,
    v512: i64,
    v513: i64,
    v514: i64,
    v515: i64,
    v516: i64,
    v517: i128,
    v518: i64,
    v519: i64,
    v52: i64,
    v520: i128,
    v521: i64,
    v522: i64,
    v523: i128,
    v524: i128,
    v525: i64,
    v526: i64,
    v527: i128,
    v528: i128,
    v529: i64,
    v53: i64,
    v530: i64,
    v531: i64,
    v532: i128,
    v533: i64,
    v534: i64,
    v535: i64,
    v536: i8,
    v537: i64,
    v538: i64,
    v539: i64,
    v54: i8,
    v540: i64,
    v541: i64,
    v542: i64,
    v543: i64,
    v544: i64,
    v545: i64,
    v546: i64,
    v547: i64,
    v548: i64,
    v549: i64,
    v55: i64,
    v550: i64,
    v551: i64,
    v552: i64,
    v553: i64,
    v554: i64,
    v555: i64,
    v556: i64,
    v557: i64,
    v558: i64,
    v559: i64,
    v56: i64,
    v560: i64,
    v561: i64,
    v562: i64,
    v563: i64,
    v564: i64,
    v565: i64,
    v566: i64,
    v567: i64,
    v568: i64,
    v569: i64,
    v57: i64,
    v570: i64,
    v571: i64,
    v572: i64,
    v573: i128,
    v574: i64,
    v575: i64,
    v576: i64,
    v577: i128,
    v578: i64,
    v579: i64,
    v58: i64,
    v580: i128,
    v581: i64,
    v582: i128,
    v583: i64,
    v584: i64,
    v585: i64,
    v586: i64,
    v587: i64,
    v588: i64,
    v589: i64,
    v59: i64,
    v590: i64,
    v591: i64,
    v592: i64,
    v593: i128,
    v594: i64,
    v595: i64,
    v596: i64,
    v597: i64,
    v598: i64,
    v599: i64,
    v6: i64,
    v60: i64,
    v600: i64,
    v601: i64,
    v602: i128,
    v603: i64,
    v604: i64,
    v605: i128,
    v606: i128,
    v607: i64,
    v608: i128,
    v609: i64,
    v61: i128,
    v610: i128,
    v611: i64,
    v612: i64,
    v613: i64,
    v614: i64,
    v615: i64,
    v616: i64,
    v617: i64,
    v618: i64,
    v619: i64,
    v62: i128,
    v620: i64,
    v621: i64,
    v622: i64,
    v623: i64,
    v624: i64,
    v625: i128,
    v626: i64,
    v627: i64,
    v628: i64,
    v629: i128,
    v63: i128,
    v630: i64,
    v631: i64,
    v632: i64,
    v633: i128,
    v634: i128,
    v635: i64,
    v636: i128,
    v637: i64,
    v638: i64,
    v639: i64,
    v64: i64,
    v640: i64,
    v641: i64,
    v642: i64,
    v643: i64,
    v644: i128,
    v645: i128,
    v646: i128,
    v647: i128,
    v648: i128,
    v649: i128,
    v65: i64,
    v650: i64,
    v651: i64,
    v652: i64,
    v653: i64,
    v654: i64,
    v655: i64,
    v656: i64,
    v657: i64,
    v658: i64,
    v659: i64,
    v66: i64,
    v660: i64,
    v661: i64,
    v662: i64,
    v663: i64,
    v664: i64,
    v665: i64,
    v666: i64,
    v667: i64,
    v668: i64,
    v669: i64,
    v67: i64,
    v670: i64,
    v671: i64,
    v672: i64,
    v673: i64,
    v674: i64,
    v675: i64,
    v676: i64,
    v677: i64,
    v678: i64,
    v679: i64,
    v68: i64,
    v680: i64,
    v681: i64,
    v682: i64,
    v683: i64,
    v684: i64,
    v685: i64,
    v686: i64,
    v687: i64,
    v688: i64,
    v689: i64,
    v69: i64,
    v690: i64,
    v691: i64,
    v692: i64,
    v693: i64,
    v694: i64,
    v695: i64,
    v696: i64,
    v697: i64,
    v698: i64,
    v699: i128,
    v7: i32,
    v70: i64,
    v700: i128,
    v701: i128,
    v702: i64,
    v703: i64,
    v704: i64,
    v705: i64,
    v706: i64,
    v707: i64,
    v708: i64,
    v709: i64,
    v71: i64,
    v710: i64,
    v711: i64,
    v712: i64,
    v713: i64,
    v714: i64,
    v715: i128,
    v716: i128,
    v717: i64,
    v718: i64,
    v719: i64,
    v72: i64,
    v720: i64,
    v721: i64,
    v722: i64,
    v723: i64,
    v724: i64,
    v725: i64,
    v726: i64,
    v727: i64,
    v728: i64,
    v729: i64,
    v73: i64,
    v730: i64,
    v731: i64,
    v732: i64,
    v733: i64,
    v734: i64,
    v735: i64,
    v736: i64,
    v737: i64,
    v738: i64,
    v739: i64,
    v74: i64,
    v740: i64,
    v741: i64,
    v742: i64,
    v743: i64,
    v744: i64,
    v745: i64,
    v746: i64,
    v747: i64,
    v748: i64,
    v749: i64,
    v75: i64,
    v750: i64,
    v751: i64,
    v752: i64,
    v753: i64,
    v754: i64,
    v755: i64,
    v756: i64,
    v757: i64,
    v758: i64,
    v759: i128,
    v76: i128,
    v760: i64,
    v761: i64,
    v762: i64,
    v763: i128,
    v764: i128,
    v765: i128,
    v766: i128,
    v767: i64,
    v768: i64,
    v769: i128,
    v77: i64,
    v770: i128,
    v771: i128,
    v772: i64,
    v773: i128,
    v774: i64,
    v775: i64,
    v776: i64,
    v777: i64,
    v778: i64,
    v779: i64,
    v78: i64,
    v780: i64,
    v781: i64,
    v782: i64,
    v783: i64,
    v784: i64,
    v785: i64,
    v786: i32,
    v787: i32,
    v788: i32,
    v789: i64,
    v79: i64,
    v790: i64,
    v791: i64,
    v792: i64,
    v793: i64,
    v794: i128,
    v795: i64,
    v796: i64,
    v797: i64,
    v798: i64,
    v799: i64,
    v8: u32,
    v80: i64,
    v800: i64,
    v801: i64,
    v802: i64,
    v803: i128,
    v804: i64,
    v805: i64,
    v806: i128,
    v807: i64,
    v808: i64,
    v809: i64,
    v81: i128,
    v810: i128,
    v811: i128,
    v812: i64,
    v813: i64,
    v814: i128,
    v815: i64,
    v816: i64,
    v817: i64,
    v818: i64,
    v819: i64,
    v82: i128,
    v820: i64,
    v821: i64,
    v822: i64,
    v823: i64,
    v824: i64,
    v825: i64,
    v826: i64,
    v827: i64,
    v828: i128,
    v83: i128,
    v830: i64,
    v831: i128,
    v832: i64,
    v833: i128,
    v834: i64,
    v835: i64,
    v836: i128,
    v837: i128,
    v838: i64,
    v839: i64,
    v84: i128,
    v840: i32,
    v841: i32,
    v842: i128,
    v843: i64,
    v844: i64,
    v845: i128,
    v846: i64,
    v847: i64,
    v848: i128,
    v849: i128,
    v85: i64,
    v850: i128,
    v851: i128,
    v852: i64,
    v853: i64,
    v854: i128,
    v855: i8,
    v856: i64,
    v857: i64,
    v858: i64,
    v859: i64,
    v86: i64,
    v860: i64,
    v861: i128,
    v862: i64,
    v863: i128,
    v864: i64,
    v865: i128,
    v866: i64,
    v867: i64,
    v868: i64,
    v869: i64,
    v87: i128,
    v870: i64,
    v871: i64,
    v872: i64,
    v873: i64,
    v874: i32,
    v875: i64,
    v876: i64,
    v877: i64,
    v878: i64,
    v879: i64,
    v88: i64,
    v880: i64,
    v881: u64,
    v882: i64,
    v883: i128,
    v884: i64,
    v885: i64,
    v886: u32,
    v887: i64,
    v888: i32,
    v889: u64,
    v89: i64,
    v890: i64,
    v891: i64,
    v892: i128,
    v893: i64,
    v894: i64,
    v895: i64,
    v896: i128,
    v897: i64,
    v898: i64,
    v899: i64,
    v9: i64,
    v90: i64,
    v900: i64,
    v901: i64,
    v902: i64,
    v903: i128,
    v904: i128,
    v905: i128,
    v906: i64,
    v907: i64,
    v908: u32,
    v909: i64,
    v91: i64,
    v910: i64,
    v911: i64,
    v912: i64,
    v913: i64,
    v914: i64,
    v915: i64,
    v916: i64,
    v917: i64,
    v918: i128,
    v919: i128,
    v92: i64,
    v920: i128,
    v921: i64,
    v922: i64,
    v923: i64,
    v924: i64,
    v925: i128,
    v926: i128,
    v927: i64,
    v928: i64,
    v929: u32,
    v93: i64,
    v930: i64,
    v931: i64,
    v932: i64,
    v933: i64,
    v934: i128,
    v935: i128,
    v936: i128,
    v937: i64,
    v938: i128,
    v939: i128,
    v94: i64,
    v940: i128,
    v941: i128,
    v942: i64,
    v943: i64,
    v944: i64,
    v945: i128,
    v946: i128,
    v947: i128,
    v948: i64,
    v949: i64,
    v95: i64,
    v950: i64,
    v951: i64,
    v952: i64,
    v953: i64,
    v954: i64,
    v955: i64,
    v956: i64,
    v957: i64,
    v958: i64,
    v959: i64,
    v96: i128,
    v960: i64,
    v961: i64,
    v962: i64,
    v963: i128,
    v964: i64,
    v965: i64,
    v966: i64,
    v967: i128,
    v968: i64,
    v969: i64,
    v97: i64,
    v970: i64,
    v971: i64,
    v972: i128,
    v973: i64,
    v974: i64,
    v975: i64,
    v976: i64,
    v977: i128,
    v978: i64,
    v979: i64,
    v98: i64,
    v980: i64,
    v981: i64,
    v982: i128,
    v983: i64,
    v984: i64,
    v985: i64,
    v986: i64,
    v987: i64,
    v988: i64,
    v989: i128,
    v99: i64,
    v990: i128,
    v991: i64,
    v992: i64,
    v993: i64,
    v994: i64,
    v995: i64,
    v996: i64,
    v997: i64,
    v998: i64,
    v999: i64,
    _ret: i64,
}

// split-helper 1/14 | addr=0xcc9c80 | source=crates/kr-render/src/krunker.rs:207 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cc9c80_part0(l: &mut LocalsCC9C80, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v2 = ((l.v1 as i64) as i128);
            l.v4 = 0_i64;
            l.v5 = 0_i64;
            // function_c3d110(&v6);
            l.v8 = (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v7 as i64).wrapping_rem(_d) } }) as u32);
            l.v9 = (l.v8 as i64);
            l.v10 = ((l.v8 as i64) ^ 1_i64);
            l.v11 = l.v9;
            l.v12 = l.a3;
            l.v13 = l.v10;
            l.v14 = l.v5;
            l.v15 = 2_i64;
            return Some(if ((l.v7 as i64) == 0_i64) { 1 } else { 17 });
        }
        1 => {
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.v43 = (l.v42.wrapping_add(24_i64));
            // field: Material::emissive ([f32; 4] @ +16)
            l.v41 = (l.v42.wrapping_add(16_i64));
            l.v44 = l.v41;
            // field: Material::flags ([u32; 4] @ +176)
            l.v45 = 0_i64;
            l.v46 = l.v45;
            l.v47 = 0_i64;
            l.v48 = l.v45;
            l.v49 = 0_i64;
            // *v48 = v49;
            return Some(if (l.v49 == 0_i64) { 2 } else { 3 });
        }
        2 => {
            // function_1b05960(&v46);
            return Some(3);
        }
        3 => {
            l.v36 = l.v9;
            l.v37 = l.a3;
            l.v35 = l.v10;
            l.v32 = l.v5;
            l.v31 = l.a5;
            l.v21 = l.v47;
            l.v40 = 2_i64;
            return Some(if (l.v47 >= 0_i64) { 4 } else { 6 });
        }
        4 => {
            return Some(26);
        }
        5 => {
            return Some(16);
        }
        6 => {
            l.v50 = 0_i64;
            l.v51 = 0_i64;
            // field: Material::emissive ([f32; 4] @ +16)
            l.v52 = (l.v51.wrapping_add(16_i64));
            l.v53 = l.v52;
            l.v54 = (0_i64 as i8);
            // *v53 = v54 == 0 ? 1 : v54;
            l.v16 = l.v52;
            l.v39 = l.v50;
            l.v29 = l.a5;
            l.v19 = l.v47;
            l.v23 = l.v51;
            l.v26 = 4294967296_i64;
            return Some(if ((l.v54 as i64) != 0_i64) { 7 } else { 9 });
        }
        7 => {
            return Some(47);
        }
        8 => {
            return Some(15);
        }
        9 => {
            l.v55 = (l.v51.wrapping_add(60_i64));
            l.v17 = l.v55;
            l.v33 = l.v10;
            l.v38 = l.v50;
            l.v28 = l.a5;
            l.v18 = l.v47;
            l.v22 = l.v51;
            l.v25 = 4294967296_i64;
            l.v34 = l.v10;
            l.v30 = l.a5;
            l.v20 = l.v47;
            l.v24 = l.v51;
            l.v27 = 4294967296_i64;
            return Some(if (0_i64 == 0_i64) { 10 } else { 12 });
        }
        10 => {
            return Some(108);
        }
        11 => {
            return Some(14);
        }
        12 => {
            return Some(90);
        }
        13 => {
            return Some(14);
        }
        14 => {
            return Some(15);
        }
        15 => {
            return Some(16);
        }
        16 => {
            return Some(19);
        }
        17 => {
            return Some(20);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v56 = l.v15;
            l.v57 = l.v14;
            l.v58 = l.v13;
            l.v59 = l.v12;
            l.v60 = l.v11;
            l.v62 = ((l.v61 as i64) as i128);
            l.v63 = ((l.v62 as i64) as i128);
            l.v64 = l.v60;
            l.v65 = l.v59;
            l.v66 = l.v58;
            l.v67 = l.v57;
            l.v68 = l.v56;
            return Some(if (0_i64 != 1_i64) { 21 } else { 23 });
        }
        21 => {
            return Some(43);
        }
        22 => {
            return Some(25);
        }
        23 => {
            l.v76 = ((l.v62 as i64) as i128);
            l.v71 = 0_i64;
            l.v74 = l.v60;
            l.v75 = l.v59;
            l.v73 = l.v58;
            l.v72 = l.v57;
            l.v69 = 0_i64;
            l.v70 = l.v56;
            return Some(53);
        }
        24 => {
            return Some(25);
        }
        25 => {
            return Some(26);
        }
        26 => {
            l.v15 = l.v40;
            l.v78 = l.v77;
            l.v79 = l.v21;
            l.v80 = l.v31;
            l.v14 = l.v32;
            l.v13 = l.v35;
            l.v82 = ((l.v81 as i64) as i128);
            l.v84 = ((l.v83 as i64) as i128);
            // *(int64_t *)(v4 + 312) = __asm_movsd_103(v82);
            l.v85 = l.v42;
            l.v86 = 0_i64;
            // *v85 = v86;
            l.v87 = ((l.v84 as i64) as i128);
            l.v88 = l.v36;
            l.v89 = l.v37;
            l.v90 = l.v13;
            l.v91 = l.v14;
            l.v92 = l.v15;
            return Some(if (l.v86 < 1_i64) { 27 } else { 29 });
        }
        27 => {
            return Some(45);
        }
        28 => {
            return Some(42);
        }
        29 => {
            l.v93 = 0_i64;
            l.v94 = l.v93;
            // *v94 = 0;
            return Some(if (0_i64 != 0_i64) { 30 } else { 32 });
        }
        30 => {
            return Some(88);
        }
        31 => {
            return Some(41);
        }
        32 => {
            l.v95 = 0_i64;
            return Some(if (l.v95 == 0_i64) { 33 } else { 35 });
        }
        33 => {
            return Some(88);
        }
        34 => {
            return Some(40);
        }
        35 => {
            // field: Frame::cam_pos ([f32; 4] @ +256) | *(int32_t *)(v95 + 256) = 0;
            // *(char *)(v95 + 260) = 0;
            // *(int64_t *)(v95 + 264) = 0;
            l.v96 = (0_i64 as i128);
            // *(int128_t *)v95 = (int128_t)__asm_movaps_92(v96);
            // field: Material::grad0 ([f32; 4] @ +128) | *(int128_t *)(v95 + 128) = (int128_t)__asm_movaps_92(v96);
            // field: Frame::fog_color ([f32; 4] @ +272) | *(int64_t *)(v95 + 272) = 8;
            // __asm_movups_94(*(int128_t *)(v95 + 280), v96);
            // *(int64_t *)(v95 + 296) = 8;
            // field: Frame::ambient ([f32; 4] @ +304) | *(int64_t *)(v95 + 304) = 0;
            // *(char *)(v95 + 312) = 1;
            // field: Frame::misc ([f32; 4] @ +384) | *(int64_t *)(v95 + 384) = 1;
            // *(int64_t *)(v95 + 392) = 1;
            // field: Frame::misc2 ([f32; 4] @ +400) | *(char *)(v95 + 400) = 0;
            l.v97 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g721) = (int128_t)v97;
            l.v98 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g713) = (int128_t)v98;
            // field: Material::wave ([f32; 4] @ +112) | *(int64_t *)(v4 + 112) = 1;
            // *(int64_t *)(v4 + 296) = v95;
            return Some(if (0_i64 < 3_i64) { 36 } else { 37 });
        }
        36 => {
            // *(char *)(v4 + 72) = (char)v13;
            return Some(38);
        }
        37 => {
            l.v99 = 0_i64;
            // *(char *)v99 = (char)(v79 / 128) % 2;
            l.v100 = 0_i64;
            l.v101 = 0_i64;
            // *(int64_t *)v101 = v100;
            // *(int64_t *)(v4 + (int64_t)"m_hw_params_test_format") = 0x35e9a0;
            // *(int64_t *)(v4 + (int64_t)"ams_test_format") = v99;
            // *(int64_t *)(v4 + (int64_t)"_format") = 0x35e9a0;
            // *(int64_t *)(v4 + (int64_t)&g798) = 3;
            // *(int64_t *)(v4 + (int64_t)&g799) = (int64_t)&g422;
            // *(int64_t *)(v4 + (int64_t)"M\v") = 15;
            // *(int64_t *)(v4 + (int64_t)&g802) = (int64_t)&g350;
            // *(int64_t *)(v4 + (int64_t)&g803) = v101;
            // *v94 = 0;
            // *(int64_t *)(v4 + (int64_t)&g791) = (int64_t)&g422;
            // *(int64_t *)(v4 + (int64_t)&g792) = 15;
            // *(int64_t *)(v4 + (int64_t)&g794) = 0;
            // *(int64_t *)(v4 + (int64_t)&g796) = (int64_t)"crates/kr-render/src/fast.rs";
            // *(int64_t *)(v4 + (int64_t)&g797) = 28;
            // *(int64_t *)(v4 + (int64_t)&g801) = 0x13700000001;
            // *(char *)(v4 + 72) = *(char *)v100;
            return Some(38);
        }
        38 => {
            l.v61 = ((l.v96 as i64) as i128);
            // field: Material::specular ([f32; 4] @ +64)
            l.v11 = 0_i64;
            l.v12 = 1_i64;
            return Some(20);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/14 | addr=0xcc9c80 | source=crates/kr-render/src/krunker.rs:207 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cc9c80_part1(l: &mut LocalsCC9C80, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(43);
        }
        43 => {
            l.v102 = 0_i64;
            // __writefsqword(-16, v65);
            // __writefsbyte(-8, 1);
            l.v76 = ((l.v63 as i64) as i128);
            l.v71 = l.v102;
            l.v74 = 0_i64;
            l.v75 = l.v65;
            l.v73 = l.v66;
            l.v72 = l.v67;
            l.v104 = l.v103;
            l.v69 = l.v65;
            l.v70 = l.v68;
            return Some(53);
        }
        44 => {
            return Some(45);
        }
        45 => {
            l.v150 = ((l.v87 as i64) as i128);
            l.v151 = l.v88;
            l.v152 = l.v89;
            l.v153 = l.v90;
            l.v154 = l.v91;
            l.v156 = l.v92;
            return Some(86);
        }
        46 => {
            return Some(47);
        }
        47 => {
            // function_209890(v16);
            l.v1117 = (l.v23.wrapping_add(60_i64));
            l.v17 = l.v1117;
            l.v1118 = ((l.v1115 as i64) as i128);
            l.v1119 = ((l.v1116 as i64) as i128);
            l.v33 = l.v39;
            l.v38 = l.v39;
            l.v28 = l.v29;
            l.v18 = l.v19;
            l.v22 = l.v23;
            l.v25 = l.v26;
            l.v1120 = ((l.v1115 as i64) as i128);
            l.v1121 = ((l.v1116 as i64) as i128);
            l.v34 = l.v39;
            l.v30 = l.v29;
            l.v20 = l.v19;
            l.v24 = l.v23;
            l.v27 = l.v26;
            return Some(if (0_i64 != 0_i64) { 48 } else { 50 });
        }
        48 => {
            return Some(90);
        }
        49 => {
            return Some(52);
        }
        50 => {
            return Some(108);
        }
        51 => {
            return Some(52);
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.v105 = l.v70;
            l.v106 = l.v69;
            l.v107 = l.v104;
            l.v108 = l.v72;
            l.v109 = l.v73;
            l.v110 = l.v75;
            l.v111 = l.v74;
            l.v112 = ((l.v76 as i64) as i128);
            // field: Material::specular ([f32; 4] @ +64) | *(int64_t *)(v4 + 64) = v71;
            // __writefsqword(-24, v71 + 1);
            return Some(if (l.v111 == 0_i64) { 54 } else { 83 });
        }
        54 => {
            l.v123 = 0_i64;
            l.v124 = l.v123;
            // *v124 = (int64_t)&g423;
            l.v125 = 0_i64;
            // *v125 = 15;
            l.v126 = 0_i64;
            // *v126 = (int64_t)&g600;
            l.v127 = 0_i64;
            // *v127 = 136;
            l.v128 = 0_i64;
            // *v128 = 0;
            // field: Material::emissive ([f32; 4] @ +16)
            l.v129 = (l.v107.wrapping_add(16_i64));
            // *(int64_t *)(v4 + 56) = function_1a70300(v129, v123);
            l.mem = vec![0u8; (72_i64 as usize).min(65536)];
            l.v121 = ((l.v112 as i64) as i128);
            l.v119 = l.v111;
            l.v120 = l.v110;
            l.v118 = l.v109;
            l.v117 = l.v108;
            l.v114 = l.v129;
            l.v115 = l.v105;
            return Some(if l.mem.is_empty() { 55 } else { 57 });
        }
        55 => {
            return Some(110);
        }
        56 => {
            return Some(82);
        }
        57 => {
            l.v130 = (l.mem.len() as i64);
            // *mem = 1;
            // *(int64_t *)(v130 + 8) = 1;
            // field: Material::emissive ([f32; 4] @ +16) | *(int32_t *)(v130 + 16) = 0;
            // field: MeshIn::flags (u32 @ +20) | *(char *)(v130 + 20) = 0;
            l.v131 = (0_i64 as i128);
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24) | __asm_movups_94(*(int128_t *)(v130 + 24), v131);
            // *(int64_t *)(v130 + 40) = (int64_t)&g600;
            // field: SceneSlot::generations (Vec<u32> @ +48) | *(int64_t *)(v130 + 48) = 0;
            // *(int64_t *)(v130 + 56) = 8;
            // field: Frame::sun_color ([f32; 4] @ +336) | *(int64_t *)(v4 + 336) = v130;
            // field: Material::specular ([f32; 4] @ +64) | *(int64_t *)(v130 + 64) = 0;
            // *v124 = (int64_t)"kr-joint-storagemesh.arena_allocnormalize(f.pwd)kr-reflect-depth";
            // *v125 = 16;
            // *v126 = (int64_t)&g600;
            // *v127 = 136;
            // *v128 = 0;
            // *(int64_t *)(v4 + 104) = function_1a70300(v129, v123);
            l.mem2 = vec![0u8; (72_i64 as usize).min(65536)];
            l.v121 = ((l.v131 as i64) as i128);
            l.v119 = l.v111;
            l.v120 = l.v110;
            l.v118 = l.v109;
            l.v117 = l.v108;
            l.v114 = l.v129;
            l.v115 = l.v105;
            return Some(if l.mem2.is_empty() { 58 } else { 60 });
        }
        58 => {
            return Some(110);
        }
        59 => {
            return Some(81);
        }
        60 => {
            l.v132 = (l.mem2.len() as i64);
            // *mem2 = 1;
            // *(int64_t *)(v132 + 8) = 1;
            // field: Material::emissive ([f32; 4] @ +16) | *(int32_t *)(v132 + 16) = 0;
            // field: MeshIn::flags (u32 @ +20) | *(char *)(v132 + 20) = 0;
            l.v133 = (0_i64 as i128);
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24) | __asm_movups_94(*(int128_t *)(v132 + 24), v133);
            // *(int64_t *)(v132 + 40) = (int64_t)&g600;
            // field: SceneSlot::generations (Vec<u32> @ +48) | *(int64_t *)(v132 + 48) = 0;
            // *(int64_t *)(v132 + 56) = 8;
            // *(int64_t *)(v4 + 328) = v132;
            // field: Material::specular ([f32; 4] @ +64) | *(int64_t *)(v132 + 64) = 0;
            // field: CFrag::vcolor ([f32; 4] @ +224) | *(int128_t *)(v4 + 224) = (int128_t)__asm_movaps_92(v133);
            // field: CFrag::mpos ([f32; 3] @ +240) | *(int64_t *)(v4 + 240) = 0;
            return Some(if (0_i64 == 0_i64) { 61 } else { 62 });
        }
        61 => {
            l.v135 = 0_i64;
            // field: SceneSlot::generations (Vec<u32> @ +48) | *(int64_t *)(v4 + 48) = v110;
            // __writefsqword(-16, v110);
            // __writefsbyte(-8, 1);
            l.v136 = (l.v135.wrapping_add(2_i64));
            // __writefsqword(-24, v136);
            // *(int64_t *)(v4 + 120) = v135;
            // field: Material::emissive ([f32; 4] @ +16) | *(int64_t *)(v4 + 16) = v135;
            l.v134 = l.v136;
            return Some(63);
        }
        62 => {
            l.v137 = 0_i64;
            // field: SceneSlot::generations (Vec<u32> @ +48) | *(int64_t *)(v4 + 48) = __readfsqword(-16);
            // __writefsqword(-24, v137 + 2);
            // *(int64_t *)(v4 + 120) = v137;
            // field: Material::emissive ([f32; 4] @ +16) | *(int64_t *)(v4 + 16) = v137;
            l.v134 = l.v137;
            return Some(63);
        }
        63 => {
            l.v138 = l.v134;
            // *v124 = (int64_t)&g424;
            // *v125 = 12;
            // *v126 = (int64_t)&g1;
            // *v127 = 136;
            // *v128 = 0;
            // *(int64_t *)(v4 + 200) = function_1a70300(v129, v123);
            l.mem3 = vec![0u8; (72_i64 as usize).min(65536)];
            l.v121 = ((l.v133 as i64) as i128);
            l.v119 = l.v138;
            l.v120 = l.v110;
            l.v118 = l.v109;
            l.v117 = l.v108;
            l.v114 = l.v129;
            l.v115 = l.v105;
            return Some(if l.mem3.is_empty() { 64 } else { 66 });
        }
        64 => {
            return Some(110);
        }
        65 => {
            return Some(80);
        }
        66 => {
            l.v139 = (l.mem3.len() as i64);
            // *mem3 = 1;
            // *(int64_t *)(v139 + 8) = 1;
            // field: Material::emissive ([f32; 4] @ +16) | *(int32_t *)(v139 + 16) = 0;
            // field: MeshIn::flags (u32 @ +20) | *(char *)(v139 + 20) = 0;
            l.v140 = (0_i64 as i128);
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24) | __asm_movups_94(*(int128_t *)(v139 + 24), v140);
            // *(int64_t *)(v139 + 40) = (int64_t)&g1;
            // field: SceneSlot::generations (Vec<u32> @ +48) | *(int64_t *)(v139 + 48) = 0;
            // *(int64_t *)(v139 + 56) = 8;
            // field: SceneNode::dirty_flags (u8 @ +320) | *(int64_t *)(v4 + 320) = v139;
            // field: Material::specular ([f32; 4] @ +64) | *(int64_t *)(v139 + 64) = 0;
            // *v124 = (int64_t)&g425;
            // *v125 = 12;
            // *v126 = (int64_t)&g1;
            // *v127 = 136;
            // *v128 = 0;
            // field: Material::cp (Vec<vec4<f32> @ +192) | *(int64_t *)(v4 + 192) = function_1a70300(v129, v123);
            l.mem4 = vec![0u8; (72_i64 as usize).min(65536)];
            return Some(if l.mem4.is_empty() { 67 } else { 69 });
        }
        67 => {
            return Some(110);
        }
        68 => {
            return Some(79);
        }
        69 => {
            l.v141 = (l.mem4.len() as i64);
            // *mem4 = 1;
            // *(int64_t *)(v141 + 8) = 1;
            // field: Material::emissive ([f32; 4] @ +16) | *(int32_t *)(v141 + 16) = 0;
            // field: MeshIn::flags (u32 @ +20) | *(char *)(v141 + 20) = 0;
            l.v142 = (0_i64 as i128);
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24) | __asm_movups_94(*(int128_t *)(v141 + 24), v142);
            // *(int64_t *)(v141 + 40) = (int64_t)&g1;
            // field: SceneSlot::generations (Vec<u32> @ +48) | *(int64_t *)(v141 + 48) = 0;
            // *(int64_t *)(v141 + 56) = 8;
            // field: Frame::ambient ([f32; 4] @ +304) | *(int64_t *)(v4 + 304) = v141;
            // field: Material::specular ([f32; 4] @ +64) | *(int64_t *)(v141 + 64) = 0;
            // *v124 = (int64_t)&g426;
            // *v125 = 12;
            // *v126 = (int64_t)&g1;
            // *v127 = 136;
            // *v128 = 0;
            // *(int64_t *)(v4 + 184) = function_1a70300(v129, v123);
            l.mem5 = vec![0u8; (72_i64 as usize).min(65536)];
            return Some(if l.mem5.is_empty() { 70 } else { 72 });
        }
        70 => {
            return Some(110);
        }
        71 => {
            return Some(78);
        }
        72 => {
            l.v143 = (l.mem5.len() as i64);
            // *mem5 = 1;
            // *(int64_t *)(v143 + 8) = 1;
            // field: Material::emissive ([f32; 4] @ +16) | *(int32_t *)(v143 + 16) = 0;
            // field: MeshIn::flags (u32 @ +20) | *(char *)(v143 + 20) = 0;
            l.v144 = (0_i64 as i128);
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24) | __asm_movups_94(*(int128_t *)(v143 + 24), v144);
            // *(int64_t *)(v143 + 40) = (int64_t)&g1;
            // field: SceneSlot::generations (Vec<u32> @ +48) | *(int64_t *)(v143 + 48) = 0;
            // *(int64_t *)(v143 + 56) = 8;
            // field: Frame::fog ([f32; 4] @ +288) | *(int64_t *)(v4 + 288) = v143;
            // field: Material::specular ([f32; 4] @ +64) | *(int64_t *)(v143 + 64) = 0;
            // *v124 = (int64_t)&g427;
            // *v125 = 11;
            // *v126 = (int64_t)&g2;
            // *v127 = 152;
            // *v128 = 0;
            l.v145 = 0_i64;
            l.mem6 = vec![0u8; (72_i64 as usize).min(65536)];
            l.v121 = ((l.v144 as i64) as i128);
            l.v119 = l.v138;
            l.v120 = l.v110;
            l.v118 = l.v109;
            l.v117 = l.v108;
            l.v114 = l.v145;
            l.v115 = l.v105;
            return Some(if l.mem6.is_empty() { 73 } else { 75 });
        }
        73 => {
            return Some(110);
        }
        74 => {
            return Some(77);
        }
        75 => {
            l.v146 = (l.mem6.len() as i64);
            // *mem6 = 1;
            // *(int64_t *)(v146 + 8) = 1;
            // field: Material::emissive ([f32; 4] @ +16) | *(int32_t *)(v146 + 16) = 0;
            // field: MeshIn::flags (u32 @ +20) | *(char *)(v146 + 20) = 0;
            l.v147 = (0_i64 as i128);
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24) | __asm_movups_94(*(int128_t *)(v146 + 24), v147);
            // *(int64_t *)(v146 + 40) = (int64_t)&g2;
            // field: SceneSlot::generations (Vec<u32> @ +48) | *(int64_t *)(v146 + 48) = 0;
            // *(int64_t *)(v146 + 56) = 8;
            // *(int64_t *)(v4 + 280) = v146;
            // field: Material::specular ([f32; 4] @ +64) | *(int64_t *)(v146 + 64) = 0;
            l.v122 = ((l.v147 as i64) as i128);
            l.v116 = (0_i64 as i8);
            l.v113 = l.v145;
            return Some(116);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(78);
        }
        78 => {
            return Some(79);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/14 | addr=0xcc9c80 | source=crates/kr-render/src/krunker.rs:207 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cc9c80_part2(l: &mut LocalsCC9C80, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(82);
        }
        82 => {
            return Some(85);
        }
        83 => {
            l.v148 = (0_i64 as i128);
            // field: CFrag::vcolor ([f32; 4] @ +224) | *(int128_t *)(v4 + 224) = (int128_t)__asm_movaps_92(v148);
            // field: CFrag::mpos ([f32; 3] @ +240) | *(int64_t *)(v4 + 240) = 0;
            l.v149 = 0_i64;
            // field: SceneSlot::generations (Vec<u32> @ +48) | *(int64_t *)(v4 + 48) = __readfsqword(-16);
            // __writefsqword(-24, v149 + 2);
            // *(int64_t *)(v4 + 56) = 0;
            // *(int64_t *)(v4 + 120) = v149;
            // field: Material::emissive ([f32; 4] @ +16) | *(int64_t *)(v4 + 16) = v149;
            // *(int64_t *)(v4 + 104) = 0;
            // *(int64_t *)(v4 + 200) = 0;
            // field: Material::cp (Vec<vec4<f32> @ +192) | *(int64_t *)(v4 + 192) = 0;
            // *(int64_t *)(v4 + 184) = 0;
            l.v122 = ((l.v148 as i64) as i128);
            l.v116 = (1_i64 as i8);
            l.v113 = 0_i64;
            return Some(116);
        }
        84 => {
            return Some(85);
        }
        85 => {
            return Some(86);
        }
        86 => {
            panic!("allocation failed");
            l.v121 = ((l.v150 as i64) as i128);
            l.v119 = l.v151;
            l.v120 = l.v152;
            l.v118 = l.v153;
            l.v117 = l.v154;
            l.v114 = l.v155;
            l.v115 = l.v156;
            return Some(110);
        }
        87 => {
            return Some(88);
        }
        88 => {
            panic!("allocation failed");
            l.v1038 = ((l.v84 as i64) as i128);
            l.v1039 = ((l.v82 as i64) as i128);
            l.v1040 = l.v80;
            l.v1041 = l.v79;
            l.v1042 = l.v78;
            l.v1043 = l.v15;
            return Some(112);
        }
        89 => {
            return Some(90);
        }
        90 => {
            l.v1222 = l.v25;
            l.v1223 = l.v22;
            l.v181 = l.v28;
            l.v1091 = l.v38;
            l.v1224 = l.v33;
            l.v213 = ((l.v1119 as i64) as i128);
            l.v212 = ((l.v1118 as i64) as i128);
            // *v17 = 1;
            // field: SceneSlot::generations (Vec<u32> @ +48)
            l.v1225 = (l.v1223.wrapping_add(48_i64));
            // *v1225 = *v1225 + 1;
            l.v1226 = (l.v1223.wrapping_add(40_i64));
            l.v1227 = 0_i64;
            // *(int64_t *)(v4 + 56) = v18;
            return Some(if (l.v1227 == 0_i64) { 91 } else { 97 });
        }
        91 => {
            l.v1228 = (l.v1223.wrapping_add(56_i64));
            l.v1229 = (0_i64 as u32);
            // *v1228 = v1229 + 1;
            l.v1230 = 0_i64;
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24) | *(int64_t *)(v4 + 24) = v1230;
            // field: Material::emissive ([f32; 4] @ +16)
            l.v1231 = (l.v1223.wrapping_add(16_i64));
            l.v1232 = l.v1231;
            l.v1233 = (0_i64 as i8);
            // *v1232 = v1233 == 1 ? 0 : v1233;
            l.v1092 = l.v1230;
            l.v1113 = l.v1231;
            l.v1114 = l.v1230;
            return Some(if ((l.v1233 as i64) == 1_i64) { 92 } else { 94 });
        }
        92 => {
            return Some(239);
        }
        93 => {
            return Some(96);
        }
        94 => {
            return Some(275);
        }
        95 => {
            return Some(96);
        }
        96 => {
            return Some(107);
        }
        97 => {
            // *v1226 = v1227 - 1;
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v1234 = 0_i64;
            l.v1235 = 0_i64;
            l.v1236 = (0_i64 as i32);
            l.v1237 = 0_i64;
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24) | *(int64_t *)(v4 + 24) = v1237;
            return Some(if (l.v1237 == 0_i64) { 98 } else { 100 });
        }
        98 => {
            panic!("runtime panic");
            l.v197 = l.v1234;
            l.v198 = l.v1224;
            l.v199 = l.v1223;
            l.v200 = l.v1222;
            return Some(297);
        }
        99 => {
            return Some(106);
        }
        100 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v1238 = (l.v1223.wrapping_add(16_i64));
            l.v1239 = l.v1238;
            l.v1240 = (0_i64 as i8);
            // *v1239 = v1240 == 1 ? 0 : v1240;
            l.v1092 = l.v1234;
            l.v1113 = l.v1238;
            l.v1114 = l.v1234;
            return Some(if ((l.v1240 as i64) != 1_i64) { 101 } else { 103 });
        }
        101 => {
            return Some(275);
        }
        102 => {
            return Some(105);
        }
        103 => {
            return Some(239);
        }
        104 => {
            return Some(105);
        }
        105 => {
            return Some(106);
        }
        106 => {
            return Some(107);
        }
        107 => {
            return Some(108);
        }
        108 => {
            // function_1724b0("Mix of internally allocated and externally provided IDsassertion failed: instance_desc.display.is_none()Implementation d...
            l.v946 = ((l.v1120 as i64) as i128);
            l.v947 = ((l.v1121 as i64) as i128);
            l.v948 = l.v34;
            l.v949 = l.v30;
            l.v950 = l.v20;
            l.v951 = l.v24;
            l.v952 = l.v27;
            return Some(114);
        }
        109 => {
            return Some(110);
        }
        110 => {
            panic!("allocation failed");
            l.v157 = ((l.v121 as i64) as i128);
            l.v158 = l.v119;
            l.v159 = l.v120;
            l.v160 = l.v118;
            l.v161 = l.v117;
            l.v162 = l.v114;
            l.v163 = l.v115;
            return Some(237);
        }
        111 => {
            return Some(112);
        }
        112 => {
            panic!("allocation failed");
            // field: Material::emissive ([f32; 4] @ +16)
            l.v16 = (l.v1042.wrapping_add(16_i64));
            l.v1115 = ((l.v1038 as i64) as i128);
            l.v1116 = ((l.v1039 as i64) as i128);
            l.v39 = 128_i64;
            l.v29 = l.v1040;
            l.v19 = l.v1041;
            l.v23 = l.v1042;
            l.v26 = l.v1043;
            return Some(47);
        }
        113 => {
            return Some(114);
        }
        114 => {
            panic!("allocation failed");
            // field: Material::emissive ([f32; 4] @ +16)
            l.v988 = (l.v951.wrapping_add(16_i64));
            l.v989 = ((l.v946 as i64) as i128);
            l.v990 = ((l.v947 as i64) as i128);
            l.v991 = l.v948;
            l.v992 = 32_i64;
            l.v993 = l.v949;
            l.v994 = l.v950;
            l.v995 = l.v951;
            l.v996 = l.v952;
            return Some(277);
        }
        115 => {
            return Some(116);
        }
        116 => {
            l.v1122 = l.v113;
            l.v1123 = ((l.v122 as i64) as i128);
            // *(int128_t *)(v4 + (int64_t)"P\r") = (int128_t)__asm_movaps_92(v1123);
            l.v1124 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g667) = (int128_t)v1124;
            l.v1125 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g665) = (int128_t)v1125;
            l.v1126 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g664) = (int128_t)v1126;
            l.v1127 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g662) = (int128_t)v1127;
            l.v1128 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g659) = (int128_t)v1128;
            l.v1129 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g661) = (int128_t)v1129;
            l.v1130 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g608) = (int128_t)v1130;
            // *(int64_t *)(v4 + (int64_t)&g610) = 0;
            l.v1131 = 0_i64;
            l.v1132 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g670) = (int128_t)v1132;
            l.v1133 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g669) = (int128_t)v1133;
            l.v1134 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g672) = (int128_t)v1134;
            l.v1135 = 0_i64;
            l.v1136 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g671) = (int128_t)v1136;
            l.v1137 = 0_i64;
            // *(int64_t *)(v4 + (int64_t)&g614) = v1137;
            l.v1138 = 0_i64;
            l.v1139 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g612) = (int128_t)v1139;
            l.v1140 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g656), v1140);
            l.v1141 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g654), v1141);
            l.v1142 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g668) = (int128_t)v1142;
            l.v1143 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g602) = (int128_t)v1143;
            l.v1144 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g603) = (int128_t)v1144;
            // *(int32_t *)(v4 + (int64_t)&g604) = 0;
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g639), v1123);
            l.v1145 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g658) = (int128_t)v1145;
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g709), v1123);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g711), v1123);
            return Some(if ((l.v116 as i64) == 0_i64) { 117 } else { 118 });
        }
        117 => {
            l.v1148 = 0_i64;
            // __writefsqword(-16, v110);
            // __writefsbyte(-8, 1);
            l.v1146 = l.v1148;
            l.v1147 = l.v110;
            return Some(119);
        }
        118 => {
            l.v1146 = 0_i64;
            l.v1147 = 0_i64;
            return Some(119);
        }
        119 => {
            l.v1149 = l.v1147;
            l.v1150 = (l.v1146.wrapping_add(4_i64));
            l.v1151 = (l.v1146.wrapping_add(5_i64));
            // __writefsqword(-24, v1151);
            l.v1152 = l.v1131;
            // *v1152 = 0;
            // *(int64_t *)(v4 + (int64_t)&g722) = 4;
            l.v1153 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g723), v1153);
            // *(int64_t *)(v4 + (int64_t)&g724) = 8;
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g725), v1153);
            // *(int64_t *)(v4 + (int64_t)&g726) = 4;
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)"q\f"), v1153);
            // *(int64_t *)(v4 + (int64_t)&g727) = 4;
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g728), v1153);
            // *(int64_t *)(v4 + (int64_t)&g729) = 8;
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g730), v1153);
            // *(int64_t *)(v4 + (int64_t)&g731) = 4;
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g732), v1153);
            // *(int64_t *)(v4 + (int64_t)&g733) = 4;
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g734), v1153);
            // *(int64_t *)(v4 + (int64_t)&g735) = 8;
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g736), v1153);
            // *(int64_t *)(v4 + (int64_t)&g737) = 4;
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g738), v1153);
            // *(int64_t *)(v4 + (int64_t)&g739) = 4;
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)"H\r"), v1153);
            // *(int64_t *)(v4 + (int64_t)&g740) = 8;
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g741), v1153);
            // *(int64_t *)(v4 + (int64_t)&g742) = 4;
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g743), v1153);
            // *(int64_t *)(v4 + (int64_t)&g745) = 4;
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g746), v1153);
            // *(int64_t *)(v4 + (int64_t)&g748) = 8;
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g749), v1153);
            // *(int64_t *)(v4 + (int64_t)&g751) = 4;
            // *(int64_t *)(v4 + (int64_t)&g785) = 0;
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g753), v1153);
            // *(int64_t *)(v4 + (int64_t)&g755) = 8;
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g757), v1153);
            // *(int64_t *)(v4 + (int64_t)&g759) = 8;
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g760), v1153);
            // *(int64_t *)(v4 + (int64_t)&g761) = 4;
            // *(int64_t *)(v4 + (int64_t)&g762) = 0;
            // *(int64_t *)(v4 + (int64_t)&g786) = -1;
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g787), v1153);
            l.v1154 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g763), v1154);
            l.v1155 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g764), v1155);
            // *(int64_t *)(v4 + (int64_t)&g765) = v1146;
            // *(int64_t *)(v4 + (int64_t)&g766) = v1149;
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g767), v1154);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g768), v1155);
            // *(int64_t *)(v4 + (int64_t)&g769) = v1146 + 1;
            // *(int64_t *)(v4 + (int64_t)&g770) = v1149;
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g771), v1154);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g772), v1155);
            // *(int64_t *)(v4 + (int64_t)&g773) = v1146 + 2;
            // *(int64_t *)(v4 + (int64_t)&g774) = v1149;
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g775), v1154);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g776), v1155);
            // *(int64_t *)(v4 + (int64_t)&g777) = v1146 + 3;
            // *(int64_t *)(v4 + (int64_t)&g778) = v1149;
            // *(int32_t *)(v4 + (int64_t)&g779) = 0;
            // *(char *)(v4 + (int64_t)&g780) = 0;
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g781), v1154);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g782), v1155);
            // *(int64_t *)(v4 + (int64_t)&g783) = v1150;
            // *(int64_t *)(v4 + (int64_t)&g784) = v1149;
            // *(char *)(v4 + (int64_t)&g789) = (char)v109;
            l.v1156 = (0_i64 as i32);
            // *(int32_t *)(v4 + (int64_t)&g788) = v1156;
            l.v1157 = 0_i64;
            l.v1158 = l.v1157;
            // *v1158 = (int64_t)"kr-framekr-oceanfontSize\t";
            l.v1159 = 0_i64;
            // *v1159 = 8;
            l.v1160 = 0_i64;
            // *v1160 = (int64_t)"sincosf";
            l.v1161 = 0_i64;
            // *v1161 = 72;
            l.v1162 = 0_i64;
            // *v1162 = 0;
            // field: Material::emissive ([f32; 4] @ +16)
            l.v1163 = 0_i64;
            // *(int64_t *)(v4 + (int64_t)&g585) = function_1a70300(v1163, v1157);
            l.mem30 = vec![0u8; (72_i64 as usize).min(65536)];
            l.v121 = ((l.v1155 as i64) as i128);
            l.v119 = l.v1150;
            l.v120 = l.v1149;
            l.v118 = l.v1163;
            l.v117 = l.v108;
            l.v114 = l.v1122;
            l.v115 = l.v105;
            return Some(if l.mem30.is_empty() { 120 } else { 122 });
        }
        _ => None,
    }
}

// split-helper 4/14 | addr=0xcc9c80 | source=crates/kr-render/src/krunker.rs:207 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cc9c80_part3(l: &mut LocalsCC9C80, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            return Some(110);
        }
        121 => {
            return Some(236);
        }
        122 => {
            l.v1164 = (l.mem30.len() as i64);
            // *mem30 = 1;
            // *(int64_t *)(v1164 + 8) = 1;
            // field: Material::emissive ([f32; 4] @ +16) | *(int32_t *)(v1164 + 16) = 0;
            // field: MeshIn::flags (u32 @ +20) | *(char *)(v1164 + 20) = 0;
            l.v1165 = (0_i64 as i128);
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24) | __asm_movups_94(*(int128_t *)(v1164 + 24), v1165);
            // *(int64_t *)(v1164 + 40) = (int64_t)"sincosf";
            // field: SceneSlot::generations (Vec<u32> @ +48) | *(int64_t *)(v1164 + 48) = 0;
            // *(int64_t *)(v1164 + 56) = 8;
            // *(int64_t *)(v4 + (int64_t)&g584) = v1164;
            // field: Material::specular ([f32; 4] @ +64) | *(int64_t *)(v1164 + 64) = 0;
            // *v1158 = (int64_t)"kr-instanceskr-particleskr-pointstxtfTcustom_#nfreticles/reticle_0";
            // *v1159 = 12;
            // *v1160 = (int64_t)&g1;
            // *v1161 = 72;
            // *v1162 = 0;
            // *(int64_t *)(v4 + (int64_t)&g583) = function_1a70300(v1163, v1157);
            l.mem31 = vec![0u8; (72_i64 as usize).min(65536)];
            l.v121 = ((l.v1165 as i64) as i128);
            l.v119 = l.v1150;
            l.v120 = l.v1149;
            l.v118 = l.v1163;
            l.v117 = l.v108;
            l.v114 = l.v1122;
            l.v115 = l.v105;
            return Some(if l.mem31.is_empty() { 123 } else { 125 });
        }
        123 => {
            return Some(110);
        }
        124 => {
            return Some(235);
        }
        125 => {
            l.v1166 = (l.mem31.len() as i64);
            // *mem31 = 1;
            // *(int64_t *)(v1166 + 8) = 1;
            // field: Material::emissive ([f32; 4] @ +16) | *(int32_t *)(v1166 + 16) = 0;
            // field: MeshIn::flags (u32 @ +20) | *(char *)(v1166 + 20) = 0;
            l.v1167 = (0_i64 as i128);
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24) | __asm_movups_94(*(int128_t *)(v1166 + 24), v1167);
            // *(int64_t *)(v1166 + 40) = (int64_t)&g1;
            // field: SceneSlot::generations (Vec<u32> @ +48) | *(int64_t *)(v1166 + 48) = 0;
            // *(int64_t *)(v1166 + 56) = 8;
            // *(int64_t *)(v4 + (int64_t)&g582) = v1166;
            // field: Material::specular ([f32; 4] @ +64) | *(int64_t *)(v1166 + 64) = 0;
            // *v1158 = (int64_t)&g332;
            // *v1159 = 8;
            // *v1160 = (int64_t)&g703;
            // *v1161 = 72;
            // *v1162 = 0;
            // *(int64_t *)(v4 + (int64_t)&g578) = function_1a70300(v1163, v1157);
            l.mem32 = vec![0u8; (72_i64 as usize).min(65536)];
            l.v121 = ((l.v1167 as i64) as i128);
            l.v119 = l.v1150;
            l.v120 = l.v1149;
            l.v118 = l.v1163;
            l.v117 = l.v108;
            l.v114 = l.v1122;
            l.v115 = l.v105;
            return Some(if l.mem32.is_empty() { 126 } else { 128 });
        }
        126 => {
            return Some(110);
        }
        127 => {
            return Some(234);
        }
        128 => {
            l.v1168 = (l.mem32.len() as i64);
            // *mem32 = 1;
            // *(int64_t *)(v1168 + 8) = 1;
            // field: Material::emissive ([f32; 4] @ +16) | *(int32_t *)(v1168 + 16) = 0;
            // field: MeshIn::flags (u32 @ +20) | *(char *)(v1168 + 20) = 0;
            l.v1169 = (0_i64 as i128);
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24) | __asm_movups_94(*(int128_t *)(v1168 + 24), v1169);
            // *(int64_t *)(v1168 + 40) = (int64_t)&g703;
            // field: SceneSlot::generations (Vec<u32> @ +48) | *(int64_t *)(v1168 + 48) = 0;
            // *(int64_t *)(v1168 + 56) = 8;
            // *(int64_t *)(v4 + (int64_t)&g577) = v1168;
            // field: Material::specular ([f32; 4] @ +64) | *(int64_t *)(v1168 + 64) = 0;
            // *v1158 = (int64_t)"kr-particleskr-pointstxtfTcustom_#nfreticles/reticle_0";
            // *v1159 = 12;
            // *v1160 = (int64_t)&g800;
            // *v1161 = 40;
            // *v1162 = 0;
            // *(int64_t *)(v4 + (int64_t)&g575) = function_1a70300(v1163, v1157);
            l.mem33 = vec![0u8; (72_i64 as usize).min(65536)];
            l.v121 = ((l.v1169 as i64) as i128);
            l.v119 = l.v1150;
            l.v120 = l.v1149;
            l.v118 = l.v1163;
            l.v117 = l.v108;
            l.v114 = l.v1122;
            l.v115 = l.v105;
            return Some(if l.mem33.is_empty() { 129 } else { 131 });
        }
        129 => {
            return Some(110);
        }
        130 => {
            return Some(233);
        }
        131 => {
            l.v1170 = (l.mem33.len() as i64);
            // *mem33 = 1;
            // *(int64_t *)(v1170 + 8) = 1;
            // field: Material::emissive ([f32; 4] @ +16) | *(int32_t *)(v1170 + 16) = 0;
            // field: MeshIn::flags (u32 @ +20) | *(char *)(v1170 + 20) = 0;
            l.v1171 = (0_i64 as i128);
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24) | __asm_movups_94(*(int128_t *)(v1170 + 24), v1171);
            // *(int64_t *)(v1170 + 40) = (int64_t)&g800;
            // field: SceneSlot::generations (Vec<u32> @ +48) | *(int64_t *)(v1170 + 48) = 0;
            // *(int64_t *)(v1170 + 56) = 8;
            // *(int64_t *)(v4 + (int64_t)&g574) = v1170;
            // field: Material::specular ([f32; 4] @ +64) | *(int64_t *)(v1170 + 64) = 0;
            // *v1158 = (int64_t)"kr-pointstxtfTcustom_#nfreticles/reticle_0";
            // *v1159 = 9;
            // *v1160 = (int64_t)"sincosf";
            // *v1161 = 40;
            // *v1162 = 0;
            l.v1172 = 0_i64;
            l.mem34 = vec![0u8; (72_i64 as usize).min(65536)];
            l.v121 = ((l.v1171 as i64) as i128);
            l.v119 = l.v1150;
            l.v120 = l.v1149;
            l.v118 = l.v1172;
            l.v117 = l.v108;
            l.v114 = l.v1122;
            l.v115 = l.v105;
            return Some(if l.mem34.is_empty() { 132 } else { 134 });
        }
        132 => {
            return Some(110);
        }
        133 => {
            return Some(232);
        }
        134 => {
            l.v1173 = (l.mem34.len() as i64);
            // *(int64_t *)(v4 + (int64_t)"o.2") = v1172;
            // *mem34 = 1;
            // *(int64_t *)(v1173 + 8) = 1;
            // field: Material::emissive ([f32; 4] @ +16) | *(int32_t *)(v1173 + 16) = 0;
            // field: MeshIn::flags (u32 @ +20) | *(char *)(v1173 + 20) = 0;
            l.v1174 = (0_i64 as i128);
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24) | __asm_movups_94(*(int128_t *)(v1173 + 24), v1174);
            // *(int64_t *)(v1173 + 40) = (int64_t)"sincosf";
            // field: SceneSlot::generations (Vec<u32> @ +48) | *(int64_t *)(v1173 + 48) = 0;
            // *(int64_t *)(v1173 + 56) = 8;
            // *(int64_t *)(v4 + (int64_t)"x86-64.so.2") = v1173;
            // field: Material::specular ([f32; 4] @ +64) | *(int64_t *)(v1173 + 64) = 0;
            l.v1175 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g674) = (int128_t)v1175;
            // field: Material::grad2 ([f32; 4] @ +160) | *(int64_t *)(v4 + 160) = 0;
            // *(char *)(v4 + 168) = 0;
            l.v1176 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g673) = (int128_t)v1176;
            l.v1177 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g681) = (int128_t)v1177;
            l.v1178 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g680) = (int128_t)v1178;
            l.v1179 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g679) = (int128_t)v1179;
            l.v1180 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g678) = (int128_t)v1180;
            l.v1181 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g677) = (int128_t)v1181;
            l.v1182 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g676) = (int128_t)v1182;
            l.v1183 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g675) = (int128_t)v1183;
            l.v1184 = (0_i64 as i128);
            // __asm_movaps(v1184);
            // function_c14880();
            l.mem35 = vec![0u8; (384_i64 as usize).min(65536)];
            l.v157 = ((l.v1184 as i64) as i128);
            l.v158 = l.v1150;
            l.v159 = 1_i64;
            l.v160 = l.v1172;
            l.v161 = l.v108;
            l.v162 = l.v1122;
            l.v163 = l.v105;
            return Some(if l.mem35.is_empty() { 135 } else { 137 });
        }
        135 => {
            return Some(237);
        }
        136 => {
            return Some(231);
        }
        137 => {
            l.v1185 = (l.mem35.len() as i64);
            // *(int64_t *)(v4 + (int64_t)"d-linux-x86-64.so.2") = v106;
            // *mem35 = 1;
            // *(int64_t *)(v1185 + 8) = 1;
            // memcpy: memcpy((int64_t *)(v1185 + 16), v1158, 368);
            l.v1186 = 0_i64;
            l.v1187 = 0_i64;
            // *(int32_t *)(v4 + 156) = (int32_t)v1186;
            l.v1188 = 0_i64;
            // *(int32_t *)(v4 + 152) = 368;
            // function_c0f990(v1131, v1187, v1188, 368, v1185);
            l.v1189 = (0_i64 as i128);
            l.v1190 = (0_i64 as i128);
            // __asm_movaps(v1189);
            // function_c2e670();
            l.mem36 = vec![0u8; (384_i64 as usize).min(65536)];
            l.v157 = ((l.v1189 as i64) as i128);
            l.v158 = 368_i64;
            l.v159 = l.v1188;
            l.v160 = l.v1185;
            l.v161 = l.v108;
            l.v162 = l.v1122;
            l.v163 = l.v105;
            return Some(if l.mem36.is_empty() { 138 } else { 140 });
        }
        138 => {
            return Some(237);
        }
        139 => {
            return Some(230);
        }
        140 => {
            l.v1191 = (l.mem36.len() as i64);
            // *mem36 = 1;
            // *(int64_t *)(v1191 + 8) = 1;
            // memcpy: memcpy((int64_t *)(v1191 + 16), v1158, 368);
            l.v1192 = 0_i64;
            // *(int32_t *)(v4 + 148) = (int32_t)v1192;
            l.v1193 = 0_i64;
            // field: Material::grad1 ([f32; 4] @ +144) | *(int32_t *)(v4 + 144) = 368;
            // function_c0f990(v1131, v1187, v1193, 368, v1191);
            l.mem37 = vec![0u8; (592_i64 as usize).min(65536)];
            l.v320 = l.v1152;
            l.v322 = l.v1187;
            l.v324 = l.v1135;
            l.v328 = l.v1138;
            l.v330 = ((l.v1190 as i64) as i128);
            l.v332 = l.v1193;
            l.v334 = l.v108;
            l.v336 = l.v1151;
            l.v338 = l.v1131;
            return Some(if l.mem37.is_empty() { 141 } else { 143 });
        }
        141 => {
            return Some(432);
        }
        142 => {
            return Some(229);
        }
        143 => {
            l.v1194 = (l.mem37.len() as i64);
            // *(int64_t *)(v4 + (int64_t)"/lib64/ld-linux-x86-64.so.2") = v105;
            l.v1195 = 0_i64;
            // function_c7cc60(v1195, "Maint_aoroomktslmat.tex1tex2tex3statmoonfliplitepullPostcols-2pxidleDays.dayShopSkinweartierclanTest.oddFREEshoeg...
            // function_c7cc60(v1157, (char *)&g428, 10, 1);
            l.v1196 = l.v1195;
            // memcpy: memcpy(mem37, v1196, 296);
            // memcpy: memcpy((int64_t *)(v1194 + 296), v1158, 296);
            l.v319 = l.v1152;
            l.v321 = l.v1187;
            l.v323 = l.v1135;
            l.v325 = l.v1196;
            l.v326 = l.v1195;
            l.v327 = l.v1138;
            l.v329 = ((l.v1190 as i64) as i128);
            l.v331 = 296_i64;
            l.v333 = l.v108;
            l.v335 = l.v1151;
            l.v337 = l.v1194;
            return Some(if (0_i64 == -1_i64) { 144 } else { 146 });
        }
        144 => {
            return Some(436);
        }
        145 => {
            return Some(228);
        }
        146 => {
            // *(int64_t *)(v4 + 840) = v1122;
            l.v1197 = l.v1157;
            // *v1197 = 0;
            // function_bb7810(v1138, v1194, v1157);
            l.v1198 = 0_i64;
            l.v1199 = (l.v1194.wrapping_add(40_i64));
            l.v1200 = (0_i64 as u64);
            l.v214 = 1_i64;
            l.v215 = l.v1195;
            l.v216 = (l.v1200 as i64);
            l.v217 = l.v1198;
            l.v218 = l.v1191;
            l.v219 = l.v1151;
            l.v227 = l.v1122;
            l.v220 = l.v1194;
            l.v221 = l.v1157;
            return Some(if ((l.v1200 as i64) > l.v1198) { 147 } else { 225 });
        }
        147 => {
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v1201 = (l.v1194.wrapping_add(32_i64));
            l.v1202 = 0_i64;
            l.v1203 = 0_i64;
            l.v1204 = (l.v1202.wrapping_add(l.v1203));
            // *(char *)(v1204 + 409) = 1;
            l.mem38 = vec![0u8; (6_i64 as usize).min(65536)];
            l.v222 = 1_i64;
            l.v223 = l.v1195;
            l.v224 = l.v1191;
            l.v225 = l.v1151;
            l.v226 = l.v1203;
            l.v228 = l.v1194;
            l.v229 = l.v1202;
            return Some(if l.mem38.is_empty() { 148 } else { 150 });
        }
        148 => {
            return Some(323);
        }
        149 => {
            return Some(224);
        }
        150 => {
            l.v1205 = (l.mem38.len() as i64);
            // *(int16_t *)(v1205 + 4) = (int16_t)&g666;
            // *(int32_t *)mem38 = 0x656d6163;
            // field: Material::grad0 ([f32; 4] @ +128)
            l.v1206 = (l.v1204.wrapping_add(128_i64));
            l.v1207 = 0_i64;
            l.v1208 = (l.v1204.wrapping_add(136_i64));
            return Some(if (l.v1207 != 0_i64) { 151 } else { 154 });
        }
        151 => {
            return Some(if (0_i64 != 0_i64) { 152 } else { 153 });
        }
        152 => {
            // free((int64_t *)v1207);
            return Some(153);
        }
        153 => {
            return Some(154);
        }
        154 => {
            // *v1206 = v1205;
            // *v1208 = 6;
            // *v1197 = 0;
            // function_bb7810(v1195, v1194, v1157);
            l.v1209 = 0_i64;
            l.v1210 = (0_i64 as u64);
            l.v230 = 1_i64;
            l.v231 = l.v1205;
            l.v232 = (l.v1210 as i64);
            l.v233 = l.v1209;
            l.v234 = l.v1191;
            l.v235 = l.v1151;
            l.v236 = l.v1203;
            l.v237 = l.v1194;
            l.v238 = l.v1204;
            return Some(if ((l.v1210 as i64) > l.v1209) { 155 } else { 221 });
        }
        155 => {
            l.v1211 = 0_i64;
            l.v1212 = 0_i64;
            l.v1213 = (l.v1211.wrapping_add(l.v1212));
            // *(char *)(v1213 + 409) = 1;
            l.mem39 = vec![0u8; (11_i64 as usize).min(65536)];
            l.v239 = 1_i64;
            l.v240 = l.v1205;
            l.v241 = l.v1191;
            l.v242 = l.v1151;
            l.v243 = l.v1212;
            l.v244 = l.v1194;
            l.v245 = l.v1211;
            return Some(if l.mem39.is_empty() { 156 } else { 158 });
        }
        156 => {
            return Some(411);
        }
        157 => {
            return Some(220);
        }
        158 => {
            l.v1214 = (l.mem39.len() as i64);
            // *mem39 = 0x6d61436f6874726f;
            // *(int32_t *)(v1214 + 7) = 0x6172656d;
            // field: Material::grad0 ([f32; 4] @ +128)
            l.v1215 = (l.v1213.wrapping_add(128_i64));
            l.v1216 = 0_i64;
            l.v1217 = (l.v1213.wrapping_add(136_i64));
            return Some(if (l.v1216 != 0_i64) { 159 } else { 162 });
        }
        159 => {
            return Some(if (0_i64 != 0_i64) { 160 } else { 161 });
        }
        _ => None,
    }
}

// split-helper 5/14 | addr=0xcc9c80 | source=crates/kr-render/src/krunker.rs:207 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cc9c80_part4(l: &mut LocalsCC9C80, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            // free((int64_t *)v1216);
            return Some(161);
        }
        161 => {
            return Some(162);
        }
        162 => {
            // *v1215 = v1214;
            // *v1217 = 11;
            l.mem40 = vec![0u8; (4_i64 as usize).min(65536)];
            l.v150 = ((l.v1189 as i64) as i128);
            l.v151 = 1_i64;
            l.v152 = l.v1157;
            l.v153 = l.v1214;
            l.v154 = l.v108;
            l.v155 = l.v1212;
            l.v156 = l.v1213;
            return Some(if l.mem40.is_empty() { 163 } else { 165 });
        }
        163 => {
            return Some(86);
        }
        164 => {
            return Some(219);
        }
        165 => {
            l.v1218 = (l.mem40.len() as i64);
            // *(int32_t *)mem40 = 0x3f800000;
            l.mem41 = vec![0u8; (4_i64 as usize).min(65536)];
            l.v150 = ((l.v1189 as i64) as i128);
            l.v151 = 1_i64;
            l.v152 = l.v1157;
            l.v153 = l.v1218;
            l.v154 = l.v108;
            l.v155 = l.v1212;
            l.v156 = l.v1213;
            return Some(if l.mem41.is_empty() { 166 } else { 168 });
        }
        166 => {
            return Some(86);
        }
        167 => {
            return Some(218);
        }
        168 => {
            l.v1219 = (l.mem41.len() as i64);
            // *(int32_t *)mem41 = 0x3f800000;
            l.mem42 = vec![0u8; (4_i64 as usize).min(65536)];
            l.v150 = ((l.v1189 as i64) as i128);
            l.v151 = 1_i64;
            l.v152 = l.v1157;
            l.v153 = l.v1218;
            l.v154 = l.v108;
            l.v155 = l.v1212;
            l.v156 = l.v1219;
            return Some(if l.mem42.is_empty() { 169 } else { 171 });
        }
        169 => {
            return Some(86);
        }
        170 => {
            return Some(217);
        }
        171 => {
            l.v1220 = (l.mem42.len() as i64);
            // *(int32_t *)mem42 = 0x3f800000;
            l.mem43 = vec![0u8; (4_i64 as usize).min(65536)];
            l.v150 = ((l.v1189 as i64) as i128);
            l.v151 = 1_i64;
            l.v152 = l.v1157;
            l.v153 = l.v1218;
            l.v154 = l.v108;
            l.v155 = l.v1220;
            l.v156 = l.v1219;
            return Some(if l.mem43.is_empty() { 172 } else { 174 });
        }
        172 => {
            return Some(86);
        }
        173 => {
            return Some(216);
        }
        174 => {
            // *(int64_t *)(v4 + 832) = (int64_t)mem43;
            // *(int32_t *)mem43 = 0x3f800000;
            l.mem44 = vec![0u8; (4_i64 as usize).min(65536)];
            l.v150 = ((l.v1189 as i64) as i128);
            l.v151 = 1_i64;
            l.v152 = l.v1157;
            l.v153 = l.v1218;
            l.v154 = l.v108;
            l.v155 = l.v1220;
            l.v156 = l.v1219;
            return Some(if l.mem44.is_empty() { 175 } else { 177 });
        }
        175 => {
            return Some(86);
        }
        176 => {
            return Some(215);
        }
        177 => {
            // *(int64_t *)(v4 + 824) = (int64_t)mem44;
            // *(int32_t *)mem44 = 0x3f800000;
            l.mem45 = vec![0u8; (4_i64 as usize).min(65536)];
            l.v150 = ((l.v1189 as i64) as i128);
            l.v151 = 1_i64;
            l.v152 = l.v1157;
            l.v153 = l.v1218;
            l.v154 = l.v108;
            l.v155 = l.v1220;
            l.v156 = l.v1219;
            return Some(if l.mem45.is_empty() { 178 } else { 180 });
        }
        178 => {
            return Some(86);
        }
        179 => {
            return Some(214);
        }
        180 => {
            // *(int64_t *)(v4 + 816) = (int64_t)mem45;
            // *(int32_t *)mem45 = 0x3f800000;
            l.mem46 = vec![0u8; (4_i64 as usize).min(65536)];
            l.v150 = ((l.v1189 as i64) as i128);
            l.v151 = 1_i64;
            l.v152 = l.v1157;
            l.v153 = l.v1218;
            l.v154 = l.v108;
            l.v155 = l.v1220;
            l.v156 = l.v1219;
            return Some(if l.mem46.is_empty() { 181 } else { 183 });
        }
        181 => {
            return Some(86);
        }
        182 => {
            return Some(213);
        }
        183 => {
            // *(int64_t *)(v4 + 808) = (int64_t)mem46;
            // *(int32_t *)mem46 = 0x3f800000;
            l.mem47 = vec![0u8; (4_i64 as usize).min(65536)];
            l.v150 = ((l.v1189 as i64) as i128);
            l.v151 = 1_i64;
            l.v152 = l.v1157;
            l.v153 = l.v1218;
            l.v154 = l.v108;
            l.v155 = l.v1220;
            l.v156 = l.v1219;
            return Some(if l.mem47.is_empty() { 184 } else { 186 });
        }
        184 => {
            return Some(86);
        }
        185 => {
            return Some(212);
        }
        186 => {
            // *(int64_t *)(v4 + 800) = (int64_t)mem47;
            // *(int32_t *)mem47 = 0x3f800000;
            l.mem48 = vec![0u8; (4_i64 as usize).min(65536)];
            l.v150 = ((l.v1189 as i64) as i128);
            l.v151 = 1_i64;
            l.v152 = l.v1157;
            l.v153 = l.v1218;
            l.v154 = l.v108;
            l.v155 = l.v1220;
            l.v156 = l.v1219;
            return Some(if l.mem48.is_empty() { 187 } else { 189 });
        }
        187 => {
            return Some(86);
        }
        188 => {
            return Some(211);
        }
        189 => {
            // *(int64_t *)(v4 + 792) = (int64_t)mem48;
            // *(int32_t *)mem48 = 0;
            l.mem49 = vec![0u8; (4_i64 as usize).min(65536)];
            l.v150 = ((l.v1189 as i64) as i128);
            l.v151 = 1_i64;
            l.v152 = l.v1157;
            l.v153 = l.v1218;
            l.v154 = l.v108;
            l.v155 = l.v1220;
            l.v156 = l.v1219;
            return Some(if l.mem49.is_empty() { 190 } else { 192 });
        }
        190 => {
            return Some(86);
        }
        191 => {
            return Some(210);
        }
        192 => {
            // *(int64_t *)(v4 + 784) = (int64_t)mem49;
            // *(int32_t *)mem49 = 0;
            l.mem50 = vec![0u8; (1_i64 as usize).min(65536)];
            l.v164 = ((l.v1189 as i64) as i128);
            l.v165 = 1_i64;
            l.v166 = l.v1157;
            l.v167 = l.v1218;
            l.v168 = l.v108;
            l.v169 = l.v1220;
            l.v170 = l.v1219;
            return Some(if l.mem50.is_empty() { 193 } else { 195 });
        }
        193 => {
            return Some(279);
        }
        194 => {
            return Some(209);
        }
        195 => {
            // *(int64_t *)(v4 + 776) = (int64_t)mem50;
            // *(char *)mem50 = 1;
            l.mem51 = vec![0u8; (1_i64 as usize).min(65536)];
            l.v164 = ((l.v1189 as i64) as i128);
            l.v165 = 1_i64;
            l.v166 = l.v1157;
            l.v167 = l.v1218;
            l.v168 = l.v108;
            l.v169 = l.v1220;
            l.v170 = l.v1219;
            return Some(if l.mem51.is_empty() { 196 } else { 198 });
        }
        196 => {
            return Some(279);
        }
        197 => {
            return Some(208);
        }
        198 => {
            // *(int64_t *)(v4 + 768) = (int64_t)mem51;
            // *(char *)mem51 = 1;
            l.mem52 = vec![0u8; (4_i64 as usize).min(65536)];
            l.v150 = ((l.v1189 as i64) as i128);
            l.v151 = 1_i64;
            l.v152 = l.v1157;
            l.v153 = l.v1218;
            l.v154 = l.v108;
            l.v155 = l.v1220;
            l.v156 = l.v1219;
            return Some(if l.mem52.is_empty() { 199 } else { 201 });
        }
        199 => {
            return Some(86);
        }
        _ => None,
    }
}

// split-helper 6/14 | addr=0xcc9c80 | source=crates/kr-render/src/krunker.rs:207 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cc9c80_part5(l: &mut LocalsCC9C80, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            return Some(207);
        }
        201 => {
            // *(int64_t *)(v4 + 736) = (int64_t)mem52;
            // *(int32_t *)mem52 = 0x3f800000;
            l.v1221 = (0_i64 as i8);
            // *(int64_t *)(v4 + 760) = v1218;
            // *(int64_t *)(v4 + 752) = v1219;
            // *(int64_t *)(v4 + 744) = v1220;
            l.v339 = l.v1152;
            l.v340 = l.v1187;
            l.v341 = l.v1135;
            l.v342 = l.v1196;
            l.v343 = l.v1195;
            l.v344 = l.v1138;
            l.v345 = ((l.v1190 as i64) as i128);
            l.v346 = l.v1157;
            l.v347 = l.v108;
            l.v348 = l.v1151;
            l.v349 = l.v1194;
            return Some(if ((l.v1221 as i64) != 1_i64) { 202 } else { 204 });
        }
        202 => {
            return Some(450);
        }
        203 => {
            return Some(206);
        }
        204 => {
            l.v351 = l.v1152;
            l.v352 = l.v1187;
            l.v353 = l.v1135;
            l.v354 = l.v1196;
            l.v355 = l.v1195;
            l.v356 = l.v1138;
            l.v357 = ((l.v1190 as i64) as i128);
            l.v358 = l.v108;
            l.v359 = l.v1151;
            l.v360 = 0_i64;
            l.v361 = l.v1194;
            l.v362 = 0_i64;
            return Some(454);
        }
        205 => {
            return Some(206);
        }
        206 => {
            return Some(207);
        }
        207 => {
            return Some(208);
        }
        208 => {
            return Some(209);
        }
        209 => {
            return Some(210);
        }
        210 => {
            return Some(211);
        }
        211 => {
            return Some(212);
        }
        212 => {
            return Some(213);
        }
        213 => {
            return Some(214);
        }
        214 => {
            return Some(215);
        }
        215 => {
            return Some(216);
        }
        216 => {
            return Some(217);
        }
        217 => {
            return Some(218);
        }
        218 => {
            return Some(219);
        }
        219 => {
            return Some(220);
        }
        220 => {
            return Some(223);
        }
        221 => {
            return Some(407);
        }
        222 => {
            return Some(223);
        }
        223 => {
            return Some(224);
        }
        224 => {
            return Some(227);
        }
        225 => {
            return Some(307);
        }
        226 => {
            return Some(227);
        }
        227 => {
            return Some(228);
        }
        228 => {
            return Some(229);
        }
        229 => {
            return Some(230);
        }
        230 => {
            return Some(231);
        }
        231 => {
            return Some(232);
        }
        232 => {
            return Some(233);
        }
        233 => {
            return Some(234);
        }
        234 => {
            return Some(235);
        }
        235 => {
            return Some(236);
        }
        236 => {
            return Some(237);
        }
        237 => {
            panic!("allocation failed");
            l.v164 = ((l.v157 as i64) as i128);
            l.v165 = l.v158;
            l.v166 = l.v159;
            l.v167 = l.v160;
            l.v168 = l.v161;
            l.v169 = l.v162;
            l.v170 = l.v163;
            return Some(279);
        }
        238 => {
            return Some(239);
        }
        239 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v209 = (l.v4.wrapping_add(16_i64));
            l.v1090 = 0_i64;
            l.v184 = (l.v1090.wrapping_add(664_i64));
            // field: Material::flags ([u32; 4] @ +176)
            l.v174 = 0_i64;
            l.v176 = 0_i64;
            // *v176 = v174;
            l.v178 = l.v1092;
            return Some(if (0_i64 == 0_i64) { 240 } else { 242 });
        }
        _ => None,
    }
}

// split-helper 7/14 | addr=0xcc9c80 | source=crates/kr-render/src/krunker.rs:207 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cc9c80_part6(l: &mut LocalsCC9C80, pc: usize) -> Option<usize> {
    match pc {
        240 => {
            return Some(281);
        }
        241 => {
            return Some(274);
        }
        242 => {
            return Some(if (0_i64 > -1_i64) { 243 } else { 245 });
        }
        243 => {
            return Some(281);
        }
        244 => {
            return Some(273);
        }
        245 => {
            l.v1093 = (0_i64 as i8);
            l.v1094 = 0_i64;
            // *(int64_t *)v1094 = (v1093 & 4) == 0 ? (int64_t)&g419 : 0;
            // *(int64_t *)(v4 + (int64_t)&g791) = 5;
            // *(char *)(v4 + (int64_t)&g793) = 1;
            // *(int32_t *)(v4 + (int64_t)&g792) = 48;
            l.v1095 = 0_i64;
            return Some(if (l.v1095 == 0_i64) { 246 } else { 250 });
        }
        246 => {
            // unsigned char v1097 = *(char *)v1096;
            l.v178 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 247 } else { 248 });
        }
        247 => {
            l.v1098 = 0_i64;
            // field: Material::emissive ([f32; 4] @ +16)
            l.v1099 = 0_i64;
            l.v178 = l.v1098;
            return Some(248);
        }
        248 => {
            return Some(281);
        }
        249 => {
            return Some(272);
        }
        250 => {
            l.v1100 = 0_i64;
            // field: Material::wave ([f32; 4] @ +112) | *(int64_t *)(v4 + 112) = v1100;
            l.v1101 = l.v174;
            l.v1102 = 0_i64;
            // *v1101 = v1102;
            return Some(if (l.v1102 < 1_i64) { 251 } else { 253 });
        }
        251 => {
            return Some(45);
        }
        252 => {
            return Some(271);
        }
        253 => {
            l.v1103 = 0_i64;
            return Some(if (l.v1103 == 0_i64) { 254 } else { 256 });
        }
        254 => {
            return Some(305);
        }
        255 => {
            return Some(270);
        }
        256 => {
            // *(int64_t *)(v4 + 104) = v184;
            // *(char *)(v1103 + 4) = 115;
            // *(int32_t *)v1103 = 0x742d726b;
            l.v1104 = (l.v174.wrapping_add(184_i64));
            l.v1105 = 0_i64;
            l.v1106 = 0_i64;
            // *v1105 = v1106;
            return Some(if (l.v1106 < 1_i64) { 257 } else { 259 });
        }
        257 => {
            return Some(45);
        }
        258 => {
            return Some(269);
        }
        259 => {
            l.v1107 = 0_i64;
            // field: Material::emissive ([f32; 4] @ +16)
            l.v1108 = (l.v1107.wrapping_add(16_i64));
            l.v1109 = l.v1108;
            l.v1110 = (0_i64 as i8);
            // *v1109 = v1110 == 0 ? 1 : v1110;
            l.v1083 = l.v1109;
            l.v1078 = l.v1108;
            l.v1084 = ((l.v212 as i64) as i128);
            l.v1085 = ((l.v213 as i64) as i128);
            l.v1079 = l.v1095;
            l.v1086 = 1_i64;
            l.v1087 = l.v181;
            l.v1088 = l.v1103;
            l.v1081 = l.v1107;
            l.v1089 = l.v174;
            return Some(if ((l.v1110 as i64) != 0_i64) { 260 } else { 262 });
        }
        260 => {
            return Some(299);
        }
        261 => {
            return Some(268);
        }
        262 => {
            // field: SceneSlot::generations (Vec<u32> @ +48) | *(int64_t *)(v4 + 48) = v1095;
            l.v1111 = (l.v1107.wrapping_add(40_i64));
            l.v1112 = 0_i64;
            l.v1057 = l.v1109;
            l.v1063 = l.v1108;
            l.v1051 = l.v1111;
            l.v1058 = ((l.v212 as i64) as i128);
            l.v1059 = ((l.v213 as i64) as i128);
            l.v1052 = l.v1112;
            l.v1064 = 1_i64;
            l.v1060 = l.v181;
            l.v1061 = l.v1103;
            l.v1054 = l.v1107;
            l.v1062 = l.v174;
            return Some(if (l.v1112 == 0_i64) { 263 } else { 265 });
        }
        263 => {
            return Some(315);
        }
        264 => {
            return Some(267);
        }
        265 => {
            return Some(309);
        }
        266 => {
            return Some(267);
        }
        267 => {
            return Some(268);
        }
        268 => {
            return Some(269);
        }
        269 => {
            return Some(270);
        }
        270 => {
            return Some(271);
        }
        271 => {
            return Some(272);
        }
        272 => {
            return Some(273);
        }
        273 => {
            return Some(274);
        }
        274 => {
            return Some(275);
        }
        275 => {
            // function_2095e0(v1113, v1091);
            l.v1092 = l.v1114;
            return Some(239);
        }
        276 => {
            return Some(277);
        }
        277 => {
            panic!("runtime panic");
            l.v1083 = l.v988;
            l.v1078 = l.v988;
            l.v1084 = ((l.v989 as i64) as i128);
            l.v1085 = ((l.v990 as i64) as i128);
            l.v1079 = l.v991;
            l.v1086 = l.v992;
            l.v1087 = l.v993;
            l.v1088 = l.v994;
            l.v1081 = l.v995;
            l.v1089 = l.v996;
            return Some(299);
        }
        278 => {
            return Some(279);
        }
        279 => {
            panic!("allocation failed");
            l.v63 = ((l.v164 as i64) as i128);
            l.v64 = l.v165;
            l.v65 = l.v166;
            l.v66 = l.v167;
            l.v67 = l.v168;
            l.v103 = l.v169;
            l.v68 = l.v170;
            return Some(43);
        }
        _ => None,
    }
}

// split-helper 8/14 | addr=0xcc9c80 | source=crates/kr-render/src/krunker.rs:207 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cc9c80_part7(l: &mut LocalsCC9C80, pc: usize) -> Option<usize> {
    match pc {
        280 => {
            return Some(281);
        }
        281 => {
            l.v171 = (0_i64 as i32);
            l.v172 = 0_i64;
            l.v173 = l.v174;
            l.v175 = 0_i64;
            // *v173 = v175;
            return Some(if (l.v175 == 0_i64) { 282 } else { 283 });
        }
        282 => {
            // function_1b05960(v176);
            return Some(283);
        }
        283 => {
            l.mem7 = vec![0u8; (5_i64 as usize).min(65536)];
            l.v177 = l.v178;
            l.v179 = l.v172;
            l.v180 = l.v181;
            l.v182 = l.a6;
            l.v183 = l.v184;
            l.v185 = l.v174;
            return Some(if l.mem7.is_empty() { 284 } else { 286 });
        }
        284 => {
            return Some(305);
        }
        285 => {
            return Some(296);
        }
        286 => {
            l.v196 = (l.mem7.len() as i64);
            // *(char *)(v196 + 4) = 115;
            // *(int32_t *)mem7 = 0x742d726b;
            l.mem8 = vec![0u8; (40_i64 as usize).min(65536)];
            l.v197 = l.v178;
            l.v198 = l.v172;
            l.v199 = l.v184;
            l.v200 = l.v196;
            return Some(if l.mem8.is_empty() { 287 } else { 289 });
        }
        287 => {
            return Some(297);
        }
        288 => {
            return Some(295);
        }
        289 => {
            l.v201 = (l.mem8.len() as i64);
            // *mem8 = 1;
            // *(int64_t *)(v201 + 8) = 1;
            // field: Material::emissive ([f32; 4] @ +16) | *(int64_t *)(v201 + 16) = 5;
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24) | *(int64_t *)(v201 + 24) = v196;
            // field: Material::uv0 ([f32; 4] @ +32) | *(int64_t *)(v201 + 32) = 5;
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.v202 = 0_i64;
            // function_1b1c150(v202, v184, 1, v201);
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v203 = 0_i64;
            l.v204 = (0_i64 as u32);
            l.v205 = 0_i64;
            // *(int32_t *)v205 = v171;
            // *(int32_t *)(v205 + 4) = 48;
            // *(int64_t *)(v205 + 8) = v172;
            // field: Material::emissive ([f32; 4] @ +16) | *(int64_t *)(v205 + 16) = 128;
            l.v206 = 0_i64;
            // *(int64_t *)(v4 - 16) = (int64_t)&g553;
            // *(int64_t *)(v4 - 24) = 24;
            // *(int64_t *)(v4 - 32) = (int64_t)"Device::create_query_setGreater than 2^32 nested error scopesDevice::create_bind_groupPlease report it ...
            // function_230b00(v203, v171 == 0 ? v206 : 2, v205, &g552, 0);
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v207 = 0_i64;
            l.v208 = 0_i64;
            l.v210 = 0_i64;
            l.v211 = (l.v210.wrapping_add(1_i64));
            // *v208 = v211;
            l.v194 = ((l.v212 as i64) as i128);
            l.v195 = ((l.v213 as i64) as i128);
            l.v192 = 0_i64;
            l.v193 = l.v205;
            l.v191 = l.v172;
            l.v190 = l.v207;
            l.v189 = 0_i64;
            l.v186 = l.v202;
            l.v187 = l.v203;
            l.v188 = l.v202;
            l.v87 = ((l.v212 as i64) as i128);
            l.v88 = 0_i64;
            l.v89 = l.v205;
            l.v90 = l.v172;
            l.v91 = l.v207;
            l.v92 = l.v202;
            return Some(if (0_i64 == 0_i64) { 290 } else { 292 });
        }
        290 => {
            return Some(345);
        }
        291 => {
            return Some(294);
        }
        292 => {
            return Some(45);
        }
        293 => {
            return Some(294);
        }
        294 => {
            return Some(295);
        }
        295 => {
            return Some(296);
        }
        296 => {
            return Some(297);
        }
        297 => {
            panic!("allocation failed");
            l.v214 = l.v197;
            l.v215 = l.v198;
            l.v216 = 40_i64;
            l.v217 = 8_i64;
            l.v218 = l.v181;
            l.v219 = l.a6;
            l.v220 = l.v199;
            l.v221 = l.v200;
            return Some(307);
        }
        298 => {
            return Some(299);
        }
        299 => {
            // function_209890(v1078);
            // field: SceneSlot::generations (Vec<u32> @ +48) | *(int64_t *)(v4 + 48) = v1079;
            l.v1080 = (l.v1081.wrapping_add(40_i64));
            l.v1082 = 0_i64;
            l.v1057 = l.v1083;
            l.v1063 = l.v1078;
            l.v1051 = l.v1080;
            l.v1058 = ((l.v1084 as i64) as i128);
            l.v1059 = ((l.v1085 as i64) as i128);
            l.v1052 = l.v1082;
            l.v1064 = l.v1086;
            l.v1060 = l.v1087;
            l.v1061 = l.v1088;
            l.v1054 = l.v1081;
            l.v1062 = l.v1089;
            l.v1070 = l.v1083;
            l.v1076 = l.v1078;
            l.v1071 = ((l.v1084 as i64) as i128);
            l.v1072 = ((l.v1085 as i64) as i128);
            l.v1077 = l.v1086;
            l.v1073 = l.v1087;
            l.v1074 = l.v1088;
            l.v1066 = l.v1081;
            l.v1075 = l.v1089;
            return Some(if (l.v1082 != 0_i64) { 300 } else { 302 });
        }
        300 => {
            return Some(309);
        }
        301 => {
            return Some(304);
        }
        302 => {
            return Some(315);
        }
        303 => {
            return Some(304);
        }
        304 => {
            return Some(305);
        }
        305 => {
            panic!("allocation failed");
            l.v275 = l.v177;
            l.v276 = l.v179;
            l.v277 = l.v180;
            l.v278 = l.v182;
            l.v279 = l.v274;
            l.v280 = l.v183;
            l.v281 = l.v185;
            return Some(321);
        }
        306 => {
            return Some(307);
        }
        307 => {
            panic!("index out of bounds");
            l.v222 = l.v214;
            l.v223 = l.v215;
            l.v224 = l.v218;
            l.v225 = l.v219;
            l.v226 = l.v227;
            l.v228 = l.v220;
            l.v229 = l.v221;
            return Some(323);
        }
        308 => {
            return Some(309);
        }
        309 => {
            // *v1051 = v1052 - 1;
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v1053 = (0_i64 as u32);
            l.v1055 = (l.v1053 as i64);
            l.v1056 = (0_i64 as i8);
            // *v1057 = v1056 == 1 ? 0 : v1056;
            l.v1016 = ((l.v1058 as i64) as i128);
            l.v1018 = ((l.v1059 as i64) as i128);
            l.v1020 = l.v1055;
            l.v1022 = l.v1060;
            l.v1024 = l.v1061;
            l.v1026 = l.v1054;
            l.v1028 = l.v1062;
            l.v1014 = l.v1063;
            l.v1017 = ((l.v1058 as i64) as i128);
            l.v1019 = ((l.v1059 as i64) as i128);
            l.v1021 = l.v1055;
            l.v1015 = l.v1064;
            l.v1023 = l.v1060;
            l.v1025 = l.v1061;
            l.v1027 = l.v1054;
            l.v1029 = l.v1062;
            return Some(if ((l.v1056 as i64) != 1_i64) { 310 } else { 312 });
        }
        310 => {
            return Some(325);
        }
        311 => {
            return Some(314);
        }
        312 => {
            return Some(327);
        }
        313 => {
            return Some(314);
        }
        314 => {
            return Some(315);
        }
        315 => {
            // field: SceneSlot::generations (Vec<u32> @ +48)
            l.v1065 = (l.v1066.wrapping_add(48_i64));
            l.v1067 = (0_i64 as u32);
            l.v1068 = (l.v1067 as i64);
            // *v1065 = v1067 + 1;
            l.v1069 = (0_i64 as i8);
            // *v1070 = v1069 == 1 ? 0 : v1069;
            l.v1016 = ((l.v1071 as i64) as i128);
            l.v1018 = ((l.v1072 as i64) as i128);
            l.v1020 = l.v1068;
            l.v1022 = l.v1073;
            l.v1024 = l.v1074;
            l.v1026 = l.v1066;
            l.v1028 = l.v1075;
            l.v1014 = l.v1076;
            l.v1017 = ((l.v1071 as i64) as i128);
            l.v1019 = ((l.v1072 as i64) as i128);
            l.v1021 = l.v1068;
            l.v1015 = l.v1077;
            l.v1023 = l.v1073;
            l.v1025 = l.v1074;
            l.v1027 = l.v1066;
            l.v1029 = l.v1075;
            return Some(if ((l.v1069 as i64) == 1_i64) { 316 } else { 318 });
        }
        316 => {
            return Some(327);
        }
        317 => {
            return Some(320);
        }
        318 => {
            return Some(325);
        }
        319 => {
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/14 | addr=0xcc9c80 | source=crates/kr-render/src/krunker.rs:207 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cc9c80_part8(l: &mut LocalsCC9C80, pc: usize) -> Option<usize> {
    match pc {
        320 => {
            return Some(321);
        }
        321 => {
            panic!("allocation failed");
            l.v282 = l.v275;
            l.v283 = l.v276;
            l.v284 = 256_i64;
            l.v285 = 8_i64;
            l.v286 = l.v277;
            l.v287 = l.v278;
            l.v288 = l.v279;
            l.v289 = l.v280;
            l.v290 = l.v281;
            return Some(343);
        }
        322 => {
            return Some(323);
        }
        323 => {
            panic!("allocation failed");
            l.v230 = l.v222;
            l.v231 = l.v223;
            l.v232 = 6_i64;
            l.v233 = 1_i64;
            l.v234 = l.v224;
            l.v235 = l.v225;
            l.v236 = l.v226;
            l.v237 = l.v228;
            l.v238 = l.v229;
            return Some(407);
        }
        324 => {
            return Some(325);
        }
        325 => {
            // function_2095e0(v1014, v1015);
            l.v1016 = ((l.v1017 as i64) as i128);
            l.v1018 = ((l.v1019 as i64) as i128);
            l.v1020 = l.v1021;
            l.v1022 = l.v1023;
            l.v1024 = l.v1025;
            l.v1026 = l.v1027;
            l.v1028 = l.v1029;
            return Some(327);
        }
        326 => {
            return Some(327);
        }
        327 => {
            l.v1030 = l.v1028;
            l.v1031 = l.v1026;
            l.v1032 = l.v1020;
            l.mem28 = 0_i64;
            l.v291 = 0_i64;
            l.v292 = l.v1032;
            l.v294 = l.v1031;
            l.v295 = l.v1030;
            return Some(if (l.mem28 == 0_i64) { 328 } else { 330 });
        }
        328 => {
            return Some(409);
        }
        329 => {
            return Some(342);
        }
        330 => {
            l.v1033 = l.v1024;
            l.v1034 = l.v1022;
            l.v1035 = ((l.v1018 as i64) as i128);
            l.v1036 = ((l.v1016 as i64) as i128);
            l.v1037 = l.mem28;
            // *(int32_t *)(v1037 + 4) = 0;
            l.mem29 = vec![0u8; (128_i64 as usize).min(65536)];
            l.v1038 = ((l.v1036 as i64) as i128);
            l.v1039 = ((l.v1035 as i64) as i128);
            l.v1040 = l.v1034;
            l.v1041 = l.v1033;
            l.v1042 = l.v1031;
            l.v1043 = l.v1030;
            return Some(if l.mem29.is_empty() { 331 } else { 333 });
        }
        331 => {
            return Some(112);
        }
        332 => {
            return Some(341);
        }
        333 => {
            l.v1044 = (l.mem29.len() as i64);
            // *mem29 = 1;
            // *(int64_t *)(v1044 + 8) = 1;
            // field: Material::emissive ([f32; 4] @ +16) | *(int64_t *)(v1044 + 16) = 5;
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24) | *(int64_t *)(v1044 + 24) = v1033;
            // field: Material::uv0 ([f32; 4] @ +32) | *(int64_t *)(v1044 + 32) = 5;
            // *(int32_t *)(v1044 + 40) = 48;
            // field: CSurf::has_normal (bool @ +44) | *(char *)(v1044 + 44) = 1;
            // field: SceneSlot::generations (Vec<u32> @ +48) | *(int64_t *)(v1044 + 48) = v1030;
            // *(int64_t *)(v1044 + 56) = v1031;
            // field: Material::specular ([f32; 4] @ +64) | *(int32_t *)(v1044 + 64) = (int32_t)v1032;
            // field: SceneSlot::generations (Vec<u32> @ +48) | *(int64_t *)(v1044 + 72) = *(int64_t *)(v4 + 48);
            // field: Material::pbr ([f32; 4] @ +80) | *(int64_t *)(v1044 + 80) = *(int64_t *)(v4 + 112);
            // *(char *)(v1044 + 88) = 0;
            // field: Material::extra ([f32; 4] @ +96) | *(int64_t *)(v1044 + 96) = 2;
            // *(int64_t *)(v1044 + 104) = v1037;
            // field: Material::wave ([f32; 4] @ +112) | *(int64_t *)(v1044 + 112) = 2;
            // *(int64_t *)(v1044 + 120) = 48;
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.v1045 = 0_i64;
            // function_1b1c150(v1045, *(int64_t *)(v4 + 104), 0, v1044);
            l.v1046 = l.v1030;
            l.v1047 = 0_i64;
            // *v1046 = v1047;
            return Some(if (l.v1047 == 0_i64) { 334 } else { 335 });
        }
        334 => {
            // function_1b05960((int64_t *)(v4 + (int64_t)"lose"));
            return Some(335);
        }
        335 => {
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v1048 = 0_i64;
            // field: Material::emissive ([f32; 4] @ +16)
            l.v1049 = 0_i64;
            l.v1050 = 0_i64;
            // *v1049 = v1050;
            l.v194 = ((l.v1036 as i64) as i128);
            l.v195 = ((l.v1035 as i64) as i128);
            l.v192 = l.v1044;
            l.v193 = 0_i64;
            l.v191 = l.v1032;
            l.v190 = l.v1048;
            l.v189 = l.v1034;
            l.v186 = l.v1045;
            l.v187 = l.v1031;
            l.v188 = l.v1030;
            l.v87 = ((l.v1036 as i64) as i128);
            l.v88 = l.v1044;
            l.v89 = 0_i64;
            l.v90 = l.v1032;
            l.v91 = l.v1048;
            l.v92 = l.v1030;
            return Some(if (l.v1050 < 1_i64) { 336 } else { 338 });
        }
        336 => {
            return Some(45);
        }
        337 => {
            return Some(340);
        }
        338 => {
            return Some(345);
        }
        339 => {
            return Some(340);
        }
        340 => {
            return Some(341);
        }
        341 => {
            return Some(342);
        }
        342 => {
            return Some(343);
        }
        343 => {
            panic!("index out of bounds");
            l.v291 = l.v282;
            l.v292 = l.v283;
            l.v293 = l.v288;
            l.v294 = l.v289;
            l.v295 = l.v290;
            return Some(409);
        }
        344 => {
            return Some(345);
        }
        345 => {
            l.v944 = l.v186;
            l.v910 = l.v189;
            l.v941 = ((l.v195 as i64) as i128);
            l.v945 = ((l.v194 as i64) as i128);
            l.mem17 = vec![0u8; (32_i64 as usize).min(65536)];
            l.v946 = ((l.v945 as i64) as i128);
            l.v947 = ((l.v941 as i64) as i128);
            l.v948 = l.v191;
            l.v949 = l.v910;
            l.v950 = l.v944;
            l.v951 = l.v187;
            l.v952 = l.v188;
            return Some(if l.mem17.is_empty() { 346 } else { 348 });
        }
        346 => {
            return Some(114);
        }
        347 => {
            return Some(406);
        }
        348 => {
            l.v909 = l.v190;
            l.v942 = l.v193;
            l.v953 = l.v192;
            l.v954 = (l.mem17.len() as i64);
            // *mem17 = 1;
            // *(int64_t *)(v954 + 8) = 1;
            // field: Material::emissive ([f32; 4] @ +16)
            l.v894 = (l.v4.wrapping_add(16_i64));
            // field: Material::emissive ([f32; 4] @ +16) | *(int64_t *)(v954 + 16) = *(int64_t *)v894;
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24) | *(int64_t *)(v954 + 24) = v944;
            l.v955 = 0_i64;
            l.v956 = l.v955;
            // *v956 = (int64_t)&g420;
            l.v957 = 0_i64;
            // *v957 = 13;
            l.v958 = 0_i64;
            // *v958 = 384;
            l.v959 = 0_i64;
            // *v959 = 516;
            l.v960 = 0_i64;
            // *v960 = 0;
            l.v961 = 0_i64;
            l.mem18 = vec![0u8; (72_i64 as usize).min(65536)];
            l.v121 = ((l.v945 as i64) as i128);
            l.v119 = l.v953;
            l.v120 = l.v942;
            l.v118 = l.v954;
            l.v117 = l.v909;
            l.v115 = l.v961;
            return Some(if l.mem18.is_empty() { 349 } else { 351 });
        }
        349 => {
            return Some(110);
        }
        350 => {
            return Some(405);
        }
        351 => {
            l.v962 = (l.mem18.len() as i64);
            // *(int64_t *)(v4 + 264) = v961;
            // field: Frame::fog_color ([f32; 4] @ +272) | *(int64_t *)(v4 + 272) = v954;
            // *mem18 = 1;
            // *(int64_t *)(v962 + 8) = 1;
            // field: Material::emissive ([f32; 4] @ +16) | *(int32_t *)(v962 + 16) = 0;
            // field: MeshIn::flags (u32 @ +20) | *(char *)(v962 + 20) = 0;
            l.v963 = (0_i64 as i128);
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24) | __asm_movups_94(*(int128_t *)(v962 + 24), v963);
            // *(int64_t *)(v962 + 40) = 384;
            // field: SceneSlot::generations (Vec<u32> @ +48) | *(int64_t *)(v962 + 48) = 0;
            // *(int64_t *)(v962 + 56) = 8;
            // field: Frame::cam_pos ([f32; 4] @ +256) | *(int64_t *)(v4 + 256) = v962;
            // field: Material::specular ([f32; 4] @ +64) | *(int64_t *)(v962 + 64) = 0;
            l.mem19 = vec![0u8; (256_i64 as usize).min(65536)];
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.v964 = (l.v4.wrapping_add(24_i64));
            // *v964 = (int64_t)mem19;
            l.v275 = l.v953;
            l.v276 = l.v954;
            l.v277 = l.v910;
            l.v278 = l.a6;
            l.v280 = l.v41;
            l.v281 = l.v961;
            return Some(if l.mem19.is_empty() { 352 } else { 354 });
        }
        352 => {
            return Some(321);
        }
        353 => {
            return Some(404);
        }
        354 => {
            // *v956 = (int64_t)&g416;
            // *v957 = 10;
            // *v958 = 384;
            // *v959 = 9;
            // *v960 = 0;
            l.v965 = 0_i64;
            l.mem20 = vec![0u8; (72_i64 as usize).min(65536)];
            l.v121 = ((l.v963 as i64) as i128);
            l.v119 = l.v953;
            l.v120 = l.v942;
            l.v118 = l.v965;
            l.v117 = l.v909;
            l.v115 = l.v961;
            return Some(if l.mem20.is_empty() { 355 } else { 357 });
        }
        355 => {
            return Some(110);
        }
        356 => {
            return Some(403);
        }
        357 => {
            l.v966 = (l.mem20.len() as i64);
            // *mem20 = 1;
            // *(int64_t *)(v966 + 8) = 1;
            // field: Material::emissive ([f32; 4] @ +16) | *(int32_t *)(v966 + 16) = 0;
            // field: MeshIn::flags (u32 @ +20) | *(char *)(v966 + 20) = 0;
            l.v967 = (0_i64 as i128);
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24) | __asm_movups_94(*(int128_t *)(v966 + 24), v967);
            // *(int64_t *)(v966 + 40) = 384;
            // field: SceneSlot::generations (Vec<u32> @ +48) | *(int64_t *)(v966 + 48) = 0;
            // *(int64_t *)(v966 + 56) = 8;
            // field: Material::specular ([f32; 4] @ +64) | *(int64_t *)(v966 + 64) = 0;
            l.mem21 = vec![0u8; (24_i64 as usize).min(65536)];
            l.v943 = l.v41;
            return Some(if l.mem21.is_empty() { 358 } else { 360 });
        }
        358 => {
            return Some(438);
        }
        359 => {
            return Some(402);
        }
        _ => None,
    }
}

// split-helper 10/14 | addr=0xcc9c80 | source=crates/kr-render/src/krunker.rs:207 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cc9c80_part9(l: &mut LocalsCC9C80, pc: usize) -> Option<usize> {
    match pc {
        360 => {
            l.v968 = (l.mem21.len() as i64);
            // *mem21 = 1;
            // *(int64_t *)(v968 + 8) = 1;
            // field: Material::emissive ([f32; 4] @ +16) | *(char *)(v968 + 16) = 0;
            l.v969 = 0_i64;
            // *(int64_t *)v969 = 0;
            // *(int64_t *)(v969 + 8) = 8;
            // field: Material::emissive ([f32; 4] @ +16) | *(int64_t *)(v969 + 16) = 0;
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24) | *(int64_t *)(v969 + 24) = v965;
            // field: Material::uv0 ([f32; 4] @ +32) | *(int64_t *)(v969 + 32) = v966;
            // *(int64_t *)(v969 + 40) = 384;
            // field: SceneSlot::generations (Vec<u32> @ +48) | *(int32_t *)(v969 + 48) = 9;
            // *(int64_t *)(v969 + 56) = v968;
            // *v956 = (int64_t)&g416;
            // *v957 = 10;
            // *v958 = 384;
            // *v959 = 9;
            // *v960 = 0;
            l.v970 = 0_i64;
            l.mem22 = vec![0u8; (72_i64 as usize).min(65536)];
            return Some(if l.mem22.is_empty() { 361 } else { 363 });
        }
        361 => {
            return Some(110);
        }
        362 => {
            return Some(401);
        }
        363 => {
            l.v971 = (l.mem22.len() as i64);
            // *mem22 = 1;
            // *(int64_t *)(v971 + 8) = 1;
            // field: Material::emissive ([f32; 4] @ +16) | *(int32_t *)(v971 + 16) = 0;
            // field: MeshIn::flags (u32 @ +20) | *(char *)(v971 + 20) = 0;
            l.v972 = (0_i64 as i128);
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24) | __asm_movups_94(*(int128_t *)(v971 + 24), v972);
            // *(int64_t *)(v971 + 40) = 384;
            // field: SceneSlot::generations (Vec<u32> @ +48) | *(int64_t *)(v971 + 48) = 0;
            // *(int64_t *)(v971 + 56) = 8;
            // field: Material::specular ([f32; 4] @ +64) | *(int64_t *)(v971 + 64) = 0;
            l.mem23 = vec![0u8; (24_i64 as usize).min(65536)];
            l.v943 = l.v41;
            return Some(if l.mem23.is_empty() { 364 } else { 366 });
        }
        364 => {
            return Some(438);
        }
        365 => {
            return Some(400);
        }
        366 => {
            l.v973 = (l.mem23.len() as i64);
            // *mem23 = 1;
            // *(int64_t *)(v973 + 8) = 1;
            // field: Material::emissive ([f32; 4] @ +16) | *(char *)(v973 + 16) = 0;
            l.v974 = 0_i64;
            // field: Material::specular ([f32; 4] @ +64) | *(int64_t *)(v974 + 64) = 0;
            // *(int64_t *)(v974 + 72) = 8;
            // field: Material::pbr ([f32; 4] @ +80) | *(int64_t *)(v974 + 80) = 0;
            // *(int64_t *)(v974 + 88) = v970;
            // field: Material::extra ([f32; 4] @ +96) | *(int64_t *)(v974 + 96) = v971;
            // *(int64_t *)(v974 + 104) = 384;
            // field: Material::wave ([f32; 4] @ +112) | *(int32_t *)(v974 + 112) = 9;
            // *(int64_t *)(v974 + 120) = v973;
            // *v956 = (int64_t)&g416;
            // *v957 = 10;
            // *v958 = 384;
            // *v959 = 9;
            // *v960 = 0;
            l.v975 = 0_i64;
            l.mem24 = vec![0u8; (72_i64 as usize).min(65536)];
            l.v121 = ((l.v972 as i64) as i128);
            l.v119 = l.v974;
            l.v120 = l.v942;
            l.v118 = l.v975;
            l.v117 = l.v909;
            l.v115 = l.v971;
            return Some(if l.mem24.is_empty() { 367 } else { 369 });
        }
        367 => {
            return Some(110);
        }
        368 => {
            return Some(399);
        }
        369 => {
            l.v976 = (l.mem24.len() as i64);
            // *mem24 = 1;
            // *(int64_t *)(v976 + 8) = 1;
            // field: Material::emissive ([f32; 4] @ +16) | *(int32_t *)(v976 + 16) = 0;
            // field: MeshIn::flags (u32 @ +20) | *(char *)(v976 + 20) = 0;
            l.v977 = (0_i64 as i128);
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24) | __asm_movups_94(*(int128_t *)(v976 + 24), v977);
            // *(int64_t *)(v976 + 40) = 384;
            // field: SceneSlot::generations (Vec<u32> @ +48) | *(int64_t *)(v976 + 48) = 0;
            // *(int64_t *)(v976 + 56) = 8;
            // field: Material::specular ([f32; 4] @ +64) | *(int64_t *)(v976 + 64) = 0;
            l.mem25 = vec![0u8; (24_i64 as usize).min(65536)];
            l.v943 = l.v41;
            return Some(if l.mem25.is_empty() { 370 } else { 372 });
        }
        370 => {
            return Some(438);
        }
        371 => {
            return Some(398);
        }
        372 => {
            l.v978 = (l.mem25.len() as i64);
            // *mem25 = 1;
            // *(int64_t *)(v978 + 8) = 1;
            // field: Material::emissive ([f32; 4] @ +16) | *(char *)(v978 + 16) = 0;
            l.v979 = 0_i64;
            // field: Material::grad0 ([f32; 4] @ +128) | *(int64_t *)(v979 + 128) = 0;
            // *(int64_t *)(v979 + 136) = 8;
            // field: Material::grad1 ([f32; 4] @ +144) | *(int64_t *)(v979 + 144) = 0;
            // *(int64_t *)(v979 + 152) = v975;
            // field: Material::grad2 ([f32; 4] @ +160) | *(int64_t *)(v979 + 160) = v976;
            // *(int64_t *)(v979 + 168) = 384;
            // field: Material::flags ([u32; 4] @ +176) | *(int32_t *)(v979 + 176) = 9;
            // *(int64_t *)(v979 + 184) = v978;
            // *v956 = (int64_t)&g416;
            // *v957 = 10;
            // *v958 = 384;
            // *v959 = 9;
            // *v960 = 0;
            l.v980 = 0_i64;
            l.mem26 = vec![0u8; (72_i64 as usize).min(65536)];
            l.v121 = ((l.v977 as i64) as i128);
            l.v119 = l.v979;
            l.v120 = l.v942;
            l.v118 = l.v980;
            l.v117 = l.v909;
            l.v115 = l.v976;
            return Some(if l.mem26.is_empty() { 373 } else { 375 });
        }
        373 => {
            return Some(110);
        }
        374 => {
            return Some(397);
        }
        375 => {
            l.v911 = (l.mem26.len() as i64);
            // *mem26 = 1;
            // *(int64_t *)(v911 + 8) = 1;
            // field: Material::emissive ([f32; 4] @ +16)
            l.v981 = (l.v911.wrapping_add(16_i64));
            // *(int32_t *)v981 = 0;
            // field: MeshIn::flags (u32 @ +20) | *(char *)(v911 + 20) = 0;
            l.v982 = (0_i64 as i128);
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24) | __asm_movups_94(*(int128_t *)(v911 + 24), v982);
            // *(int64_t *)(v911 + 40) = 384;
            // field: SceneSlot::generations (Vec<u32> @ +48) | *(int64_t *)(v911 + 48) = 0;
            // *(int64_t *)(v911 + 56) = 8;
            // field: Material::specular ([f32; 4] @ +64) | *(int64_t *)(v911 + 64) = 0;
            l.mem27 = vec![0u8; (24_i64 as usize).min(65536)];
            l.v943 = l.v911;
            return Some(if l.mem27.is_empty() { 376 } else { 378 });
        }
        376 => {
            return Some(438);
        }
        377 => {
            return Some(396);
        }
        378 => {
            l.v983 = (l.mem27.len() as i64);
            // *mem27 = 1;
            // *(int64_t *)(v983 + 8) = 1;
            // field: Material::emissive ([f32; 4] @ +16) | *(char *)(v983 + 16) = 0;
            l.v984 = 0_i64;
            // field: Material::cp (Vec<vec4<f32> @ +192) | *(int64_t *)(v984 + 192) = 0;
            // *(int64_t *)(v984 + 200) = 8;
            // field: CFrag::base ([f32; 3] @ +208) | *(int64_t *)(v984 + 208) = 0;
            // *(int64_t *)(v984 + 216) = v980;
            // field: CFrag::vcolor ([f32; 4] @ +224) | *(int64_t *)(v984 + 224) = v911;
            // *(int64_t *)(v984 + 232) = 384;
            // field: CFrag::mpos ([f32; 3] @ +240) | *(int32_t *)(v984 + 240) = 9;
            // *(int64_t *)(v984 + 248) = v983;
            l.v985 = 0_i64;
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.v986 = 0_i64;
            // field: Material::emissive ([f32; 4] @ +16)
            l.v895 = 0_i64;
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v987 = 0_i64;
            l.v908 = (0_i64 as u32);
            l.v988 = l.v981;
            l.v989 = ((l.v982 as i64) as i128);
            l.v990 = ((l.v941 as i64) as i128);
            l.v991 = l.v980;
            l.v992 = l.v986;
            l.v993 = l.v910;
            l.v994 = 0_i64;
            l.v995 = l.v911;
            l.v996 = l.v976;
            return Some(if ((l.v908 as i64) != 0_i64) { 379 } else { 381 });
        }
        379 => {
            return Some(277);
        }
        380 => {
            return Some(395);
        }
        381 => {
            return Some(if (0_i64 == 0_i64) { 382 } else { 388 });
        }
        382 => {
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.v997 = 0_i64;
            l.v998 = l.v895;
            l.v999 = 0_i64;
            // *v998 = v999;
            l.v1000 = 0_i64;
            l.v1001 = 0_i64;
            l.v892 = ((l.v982 as i64) as i128);
            l.v898 = l.v997;
            l.v900 = l.v1000;
            l.v902 = l.v1001;
            l.v896 = ((l.v982 as i64) as i128);
            l.v897 = l.v997;
            l.v899 = l.v1000;
            l.v901 = l.v1001;
            return Some(if (l.v999 == 0_i64) { 383 } else { 385 });
        }
        383 => {
            return Some(502);
        }
        384 => {
            return Some(387);
        }
        385 => {
            return Some(504);
        }
        386 => {
            return Some(387);
        }
        387 => {
            return Some(394);
        }
        388 => {
            l.v1002 = l.v895;
            l.v1003 = 0_i64;
            // *v1002 = v1003;
            l.v1004 = (0_i64 as i128);
            l.v1005 = 0_i64;
            l.v1006 = 0_i64;
            l.v892 = ((l.v1004 as i64) as i128);
            l.v898 = l.v987;
            l.v900 = l.v1005;
            l.v902 = l.v1006;
            l.v896 = ((l.v1004 as i64) as i128);
            l.v897 = l.v987;
            l.v899 = l.v1005;
            l.v901 = l.v1006;
            return Some(if (l.v1003 != 0_i64) { 389 } else { 391 });
        }
        389 => {
            return Some(504);
        }
        390 => {
            return Some(393);
        }
        391 => {
            return Some(502);
        }
        392 => {
            return Some(393);
        }
        393 => {
            return Some(394);
        }
        394 => {
            return Some(395);
        }
        395 => {
            return Some(396);
        }
        396 => {
            return Some(397);
        }
        397 => {
            return Some(398);
        }
        398 => {
            return Some(399);
        }
        399 => {
            return Some(400);
        }
        _ => None,
    }
}

// split-helper 11/14 | addr=0xcc9c80 | source=crates/kr-render/src/krunker.rs:207 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cc9c80_part10(l: &mut LocalsCC9C80, pc: usize) -> Option<usize> {
    match pc {
        400 => {
            return Some(401);
        }
        401 => {
            return Some(402);
        }
        402 => {
            return Some(403);
        }
        403 => {
            return Some(404);
        }
        404 => {
            return Some(405);
        }
        405 => {
            return Some(406);
        }
        406 => {
            return Some(407);
        }
        407 => {
            panic!("index out of bounds");
            l.v239 = l.v230;
            l.v240 = l.v231;
            l.v241 = l.v234;
            l.v242 = l.v235;
            l.v243 = l.v236;
            l.v244 = l.v237;
            l.v245 = l.v238;
            return Some(411);
        }
        408 => {
            return Some(409);
        }
        409 => {
            panic!("allocation failed");
            l.v296 = l.v291;
            l.v297 = l.v292;
            l.v298 = l.v293;
            l.v299 = l.v294;
            l.v300 = l.v295;
            return Some(413);
        }
        410 => {
            return Some(411);
        }
        411 => {
            panic!("allocation failed");
            return Some(415);
        }
        412 => {
            return Some(413);
        }
        413 => {
            panic!("allocation failed");
            l.v302 = l.v296;
            l.v303 = l.v297;
            l.v304 = l.v298;
            l.v305 = l.v299;
            l.v306 = l.v300;
            return Some(417);
        }
        414 => {
            return Some(415);
        }
        415 => {
            panic!("allocation failed");
            l.v246 = l.v239;
            l.v247 = l.v240;
            l.v248 = l.v241;
            l.v249 = l.v242;
            l.v250 = l.v243;
            l.v251 = l.v244;
            l.v252 = l.v245;
            return Some(419);
        }
        416 => {
            return Some(417);
        }
        417 => {
            l.v307 = (0_i64 as i8);
            // *(char *)(v305 + v302) = 32 * (char)(v307 < 91) | v307;
            l.v308 = l.v301;
            l.v309 = (l.v302.wrapping_add(1_i64));
            l.v310 = l.v303;
            l.v311 = l.v304;
            l.v312 = l.v305;
            l.v313 = l.v306;
            return Some(421);
        }
        418 => {
            return Some(419);
        }
        419 => {
            panic!("allocation failed");
            l.v253 = l.v246;
            l.v254 = l.v247;
            l.v255 = l.v248;
            l.v256 = l.v249;
            l.v257 = l.v250;
            l.v258 = l.v251;
            l.v259 = l.v252;
            return Some(434);
        }
        420 => {
            return Some(421);
        }
        421 => {
            l.v314 = l.v313;
            l.v315 = l.v312;
            l.v316 = l.v311;
            l.v317 = l.v310;
            l.v301 = l.v308;
            l.v302 = l.v309;
            l.v303 = l.v317;
            l.v304 = l.v316;
            l.v305 = l.v315;
            l.v306 = l.v314;
            return Some(if (l.v314 != l.v309) { 422 } else { 424 });
        }
        422 => {
            return Some(417);
        }
        423 => {
            return Some(431);
        }
        424 => {
            return Some(if (l.v314 < 7_i64) { 425 } else { 427 });
        }
        425 => {
            l._ret = 0_i64;
            return None;
        }
        426 => {
            return Some(427);
        }
        427 => {
            // free((int64_t *)v315);
            return Some(if (l.v316 != 0_i64) { 428 } else { 429 });
        }
        428 => {
            // free((int64_t *)v317);
            return Some(429);
        }
        429 => {
            return Some(442);
        }
        430 => {
            return Some(431);
        }
        431 => {
            return Some(432);
        }
        432 => {
            panic!("allocation failed");
            l.v318 = 0_i64;
            l.v319 = l.v320;
            l.v321 = l.v322;
            l.v323 = l.v324;
            l.v325 = l.v318;
            l.v326 = l.v318;
            l.v327 = l.v328;
            l.v329 = ((l.v330 as i64) as i128);
            l.v331 = l.v332;
            l.v333 = l.v334;
            l.v335 = l.v336;
            l.v337 = l.v338;
            return Some(436);
        }
        433 => {
            return Some(434);
        }
        434 => {
            panic!("allocation failed");
            l.v260 = l.v253;
            l.v261 = l.v254;
            l.v262 = l.v255;
            l.v263 = l.v256;
            l.v264 = l.v257;
            l.v265 = l.v258;
            l.v266 = l.v259;
            return Some(440);
        }
        435 => {
            return Some(436);
        }
        436 => {
            panic!("runtime panic");
            l.v339 = l.v319;
            l.v340 = l.v321;
            l.v341 = l.v323;
            l.v342 = l.v325;
            l.v343 = l.v326;
            l.v344 = l.v327;
            l.v345 = ((l.v329 as i64) as i128);
            l.v346 = l.v331;
            l.v347 = l.v333;
            l.v348 = l.v335;
            l.v349 = l.v337;
            return Some(450);
        }
        437 => {
            return Some(438);
        }
        438 => {
            panic!("allocation failed");
            l.v320 = 0_i64;
            l.v322 = 0_i64;
            l.v324 = 0_i64;
            l.v328 = 0_i64;
            l.v330 = ((l.v941 as i64) as i128);
            l.v332 = l.v942;
            l.v334 = l.v909;
            l.v336 = l.a6;
            l.v338 = l.v943;
            return Some(432);
        }
        439 => {
            return Some(440);
        }
        _ => None,
    }
}

// split-helper 12/14 | addr=0xcc9c80 | source=crates/kr-render/src/krunker.rs:207 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cc9c80_part11(l: &mut LocalsCC9C80, pc: usize) -> Option<usize> {
    match pc {
        440 => {
            panic!("allocation failed");
            l.v267 = l.v260;
            l.v268 = l.v261;
            l.v269 = l.v262;
            l.v270 = l.v263;
            l.v271 = l.v264;
            l.v272 = l.v265;
            l.v273 = l.v266;
            return Some(452);
        }
        441 => {
            return Some(442);
        }
        442 => {
            return Some(if (0_i64 == 0_i64) { 443 } else { 445 });
        }
        443 => {
            l.v1007 = 0_i64;
            l.dest_mem = 0_i64;
            l._ret = l.dest_mem;
            return None;
        }
        444 => {
            return Some(445);
        }
        445 => {
            l.v1008 = 0_i64;
            // unsigned char v1009 = *(char *)(v4 + (int64_t)"arams_set_tstamp_mode");
            return Some(if (0_i64 != 0_i64) { 446 } else { 447 });
        }
        446 => {
            l.v1010 = (0_i64 as i128);
            return Some(448);
        }
        447 => {
            l.v1010 = (0_i64 as i128);
            return Some(448);
        }
        448 => {
            l.v1011 = 0_i64;
            // *(int32_t *)(v1008 + (int64_t)&g630) = (int32_t)v1011;
            // *(int32_t *)(v1008 + (int64_t)&g631) = 0;
            l.v1012 = (0_i64 as i128);
            l.v1013 = (0_i64 as i128);
            // __asm_movq(*(int64_t *)(v1008 + (int64_t)&g637), v1013);
            l.v1007 = 0_i64;
            l.dest_mem = 0_i64;
            l._ret = l.dest_mem;
            return None;
        }
        449 => {
            return Some(450);
        }
        450 => {
            l.v350 = 0_i64;
            // __writefsqword(-16, v346);
            // __writefsbyte(-8, 1);
            l.v351 = l.v339;
            l.v352 = l.v340;
            l.v353 = l.v341;
            l.v354 = l.v342;
            l.v355 = l.v343;
            l.v356 = l.v344;
            l.v357 = ((l.v345 as i64) as i128);
            l.v358 = l.v347;
            l.v359 = l.v348;
            l.v360 = l.v350;
            l.v361 = l.v349;
            l.v362 = l.v346;
            return Some(454);
        }
        451 => {
            return Some(452);
        }
        452 => {
            panic!("allocation failed");
            l.v177 = l.v267;
            l.v179 = l.v268;
            l.v180 = l.v269;
            l.v182 = l.v270;
            l.v274 = l.v271;
            l.v183 = l.v272;
            l.v185 = l.v273;
            return Some(305);
        }
        453 => {
            return Some(454);
        }
        454 => {
            l.v363 = l.v362;
            l.v364 = l.v361;
            l.v365 = l.v360;
            l.v366 = l.v359;
            l.v367 = l.v358;
            l.v368 = ((l.v357 as i64) as i128);
            l.v369 = l.v356;
            l.v370 = l.v355;
            l.v371 = l.v354;
            // field: MeshOut::flags (u32 @ +36)
            l.v372 = (l.v4.wrapping_add(36_i64));
            l.v373 = (0_i64 as i32);
            // field: Material::extra ([f32; 4] @ +96)
            l.v374 = (l.v4.wrapping_add(96_i64));
            // *v374 = v367 + (int64_t)((int32_t)v367 == 0) & 0xffffffff;
            // __writefsqword(-24, v365 + 45);
            l.v375 = (0_i64 as i128);
            l.v376 = 0_i64;
            l.v377 = 0_i64;
            // *v377 = (int128_t)v376;
            l.v378 = 0_i64;
            l.v379 = 0_i64;
            // *v379 = (int128_t)v378;
            // *(int64_t *)(v4 + 976) = 0;
            l.v380 = l.v369;
            // *(int64_t *)(v4 + (int64_t)&g594) = *v380;
            l.v381 = 0_i64;
            l.v382 = 0_i64;
            // *v382 = *(int32_t *)v381;
            // field: CFrag::base ([f32; 3] @ +208)
            l.v383 = (l.v4.wrapping_add(208_i64));
            // *v383 = *v371;
            l.v384 = 0_i64;
            l.v385 = (l.v4.wrapping_add(216_i64));
            // *v385 = *(int32_t *)v384;
            // *v353 = (int128_t)__asm_movaps_92(v375);
            l.v386 = 0_i64;
            l.v387 = 0_i64;
            // *v387 = (int128_t)v386;
            l.v388 = 0_i64;
            l.v389 = 0_i64;
            // *v389 = (int128_t)v388;
            l.v390 = 0_i64;
            l.v391 = 0_i64;
            // *v391 = (int128_t)v390;
            l.v392 = 0_i64;
            l.v393 = 0_i64;
            // *v393 = (int128_t)v392;
            // *(int128_t *)(v4 + 1408) = (int128_t)__asm_movaps_92(v375);
            l.v394 = 0_i64;
            l.v395 = 0_i64;
            // *v395 = (int128_t)v394;
            l.v396 = 0_i64;
            // *v396 = 0;
            l.v397 = (l.v4.wrapping_add(40_i64));
            // *v397 = 0x1010101;
            // field: CSurf::has_normal (bool @ +44)
            l.v398 = (l.v4.wrapping_add(44_i64));
            // *v398 = 1;
            l.v399 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g718), v399);
            l.v400 = (0_i64 as i128);
            l.v401 = 0_i64;
            // __asm_movups_94(*v401, v400);
            l.v402 = 0_i64;
            l.v403 = 0_i64;
            // *v403 = (int128_t)v402;
            l.v404 = 0_i64;
            l.v405 = 0_i64;
            // *v405 = (int128_t)v404;
            l.v406 = 0_i64;
            l.v407 = 0_i64;
            // *v407 = (int128_t)v406;
            l.v408 = 0_i64;
            l.v409 = 0_i64;
            // *v409 = (int128_t)v408;
            l.v410 = 0_i64;
            l.v411 = 0_i64;
            // *v411 = (int128_t)v410;
            l.v412 = 0_i64;
            l.v413 = 0_i64;
            // *v413 = (int128_t)v412;
            l.v414 = 0_i64;
            l.v415 = 0_i64;
            // *v415 = (int128_t)v414;
            l.v416 = 0_i64;
            l.v417 = 0_i64;
            // *v417 = (int128_t)v416;
            l.v418 = 0_i64;
            l.v419 = 0_i64;
            // *v419 = (int128_t)v418;
            l.v420 = 0_i64;
            l.v421 = 0_i64;
            // *v421 = (int128_t)v420;
            l.v422 = 0_i64;
            l.v423 = 0_i64;
            // *v423 = (int128_t)v422;
            l.v424 = 0_i64;
            // *v424 = 0;
            l.v425 = 0_i64;
            l.v426 = 0_i64;
            // *v426 = (int128_t)v425;
            l.v427 = 0_i64;
            l.v428 = 0_i64;
            // *v428 = (int128_t)v427;
            l.v429 = 0_i64;
            l.v430 = 0_i64;
            // *v430 = (int128_t)v429;
            l.v431 = (l.v4.wrapping_add(84_i64));
            // *v431 = 0;
            // field: Material::pbr ([f32; 4] @ +80)
            l.v432 = (l.v4.wrapping_add(80_i64));
            // *v432 = 0;
            l.v433 = 0_i64;
            l.v434 = 0_i64;
            // *v434 = (int128_t)v433;
            l.v435 = 0_i64;
            l.v436 = 0_i64;
            // *v436 = (int128_t)v435;
            l.v437 = 0_i64;
            l.v438 = 0_i64;
            // *v438 = (int128_t)v437;
            l.v439 = 0_i64;
            l.v440 = 0_i64;
            // *v440 = (int128_t)v439;
            // memcpy: memcpy(v371, (int64_t *)v352, (int32_t)&g639);
            // memcpy: memcpy(v380, v351, 720);
            l.mem9 = vec![0u8; (0_i64 as usize).min(65536)];
            return Some(if l.mem9.is_empty() { 455 } else { 457 });
        }
        455 => {
            panic!("allocation failed");
            l.v494 = ((l.v375 as i64) as i128);
            l.v491 = l.v496;
            return Some(472);
        }
        456 => {
            return Some(471);
        }
        457 => {
            l.v497 = (l.mem9.len() as i64);
            // *mem9 = (int64_t)"0MIT-MAGIC-COOKIE-1includeascii-only.Xresources.Xdefaults`name` has too many elements";
            // *(int64_t *)(v497 + 8) = 1;
            // field: Material::emissive ([f32; 4] @ +16) | *(int64_t *)(v497 + 16) = 4;
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24) | *(int64_t *)(v497 + 24) = 0;
            // field: Material::uv0 ([f32; 4] @ +32) | *(int64_t *)(v497 + 32) = (int64_t)&g502;
            // *(int64_t *)(v497 + 40) = 1;
            // field: SceneSlot::generations (Vec<u32> @ +48) | *(int64_t *)(v497 + 48) = 0x3f8000003ecccccd;
            // *(int64_t *)(v497 + 56) = 3;
            // field: Material::specular ([f32; 4] @ +64) | *(int32_t *)(v497 + 64) = 1;
            // field: Pulled::idx (u32 @ +68) | *(int64_t *)(v497 + 68) = 0x457a0000457a0000;
            // field: Material::pbr ([f32; 4] @ +80) | *(int64_t *)(v497 + 80) = 0x4110000040a00000;
            // *(int64_t *)(v497 + 88) = 0x3ccccccd00000000;
            // field: Material::extra ([f32; 4] @ +96) | *(int64_t *)(v497 + 96) = 0x3ecccccdbecccccd;
            // __asm_movups_94(*(int128_t *)(v497 + 104), __asm_movsd(-0x48583a53fffffffe));
            // *(int32_t *)(v497 + 120) = 1;
            // *(int64_t *)(v497 + 124) = 0x43fa000043960000;
            // *(int64_t *)(v497 + 136) = 0;
            // *(int64_t *)(v497 + 152) = 4;
            // field: Material::grad2 ([f32; 4] @ +160) | *(int64_t *)(v497 + 160) = 0;
            // *(int32_t *)(v497 + 200) = 2;
            // field: Frame::fog_color ([f32; 4] @ +272) | *(int64_t *)(v497 + 272) = 0;
            l.v498 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v497 + 244), v498);
            // __asm_movups_94(*(int128_t *)(v497 + 232), v498);
            // __asm_movups_94(*(int128_t *)(v497 + 216), v498);
            // field: Frame::fog ([f32; 4] @ +288) | *(int64_t *)(v497 + 288) = 4;
            // *(int64_t *)(v497 + 296) = 0;
            // field: Frame::sun_color ([f32; 4] @ +336) | *(int32_t *)(v497 + 336) = 2;
            // field: Frame::shadow ([f32; 4] @ +352) | *(int64_t *)(v497 + 352) = 0x40e0000040a00000;
            // __asm_movups_94(*(int128_t *)(v497 + 360), v498);
            l.v499 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v497 + 376), v499);
            // *(int32_t *)(v497 + 392) = 1;
            // *(int64_t *)(v497 + 396) = 0x420c000041f00000;
            // *(int64_t *)(v497 + 408) = 0;
            // *(int64_t *)(v497 + 424) = 4;
            // field: Frame::hemi_ground ([f32; 4] @ +432) | *(int64_t *)(v497 + 432) = 0;
            // *(int32_t *)(v497 + 472) = 2;
            // *(int64_t *)(v497 + 488) = 0x44fa000044fa0000;
            // __asm_movups_94(*(int128_t *)(v497 + 496), v498);
            // __asm_movups_94(*(int128_t *)(v497 + 512), v499);
            // *(int32_t *)(v497 + 528) = 0;
            // *(int64_t *)(v497 + 544) = (int64_t)"0MIT-MAGIC-COOKIE-1includeascii-only.Xresources.Xdefaults`name` has too many elements";
            // *(int64_t *)(v497 + 552) = 1;
            // *(int64_t *)(v497 + 560) = 4;
            // *(int64_t *)(v497 + 568) = 0;
            // *(int32_t *)(v497 + 608) = 2;
            // *(int64_t *)(v497 + 624) = 0x40c0000040a00000;
            // *(int64_t *)(v497 + 632) = 0x3c23d70a00000000;
            // *(int64_t *)(v497 + 640) = 0x3f800000bf800000;
            // __asm_movups_94(*(int128_t *)(v497 + 648), __asm_movss(4));
            // *(int32_t *)(v497 + 664) = 1;
            // *(int64_t *)(v497 + 668) = 0x4448000044160000;
            // *(int64_t *)(v497 + 680) = (int64_t)"featherglow_0star_0";
            // *(int64_t *)(v497 + 688) = 7;
            // *(int64_t *)(v497 + 696) = (int64_t)&g330;
            // *(int64_t *)(v497 + 704) = 4;
            // *(int32_t *)(v497 + 744) = 2;
            // *(int64_t *)(v497 + 760) = 0x4040000040000000;
            // *(int64_t *)(v497 + 768) = 0x3be560423ba3d70a;
            // *(int64_t *)(v497 + 776) = 0x40490fdbc0490fdb;
            // __asm_movups_94(*(int128_t *)(v497 + 784), __asm_movaps(g304));
            // *(int32_t *)(v497 + 800) = 1;
            // *(int64_t *)(v497 + 804) = 0x44e10000447a0000;
            // *(int64_t *)(v497 + 816) = (int64_t)"glow_0star_0";
            // *(int64_t *)(v497 + 824) = 6;
            // *(int64_t *)(v497 + 832) = (int64_t)&g333;
            // *(int64_t *)(v497 + 840) = 2;
            // *(int32_t *)(v497 + (int64_t)&g574) = 2;
            // *(int64_t *)(v497 + (int64_t)&g577) = 0x3f4ccccd3f000000;
            l.v500 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v497 + (int64_t)&g578), v500);
            l.v501 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v497 + (int64_t)&g583), v501);
            // *(int32_t *)(v497 + (int64_t)&g585) = 1;
            // *(int64_t *)(v497 + (int64_t)&g586) = 0x44e10000447a0000;
            // *(int64_t *)(v497 + (int64_t)&g588) = (int64_t)"star_0";
            // *(int64_t *)(v497 + (int64_t)&g590) = 6;
            // *(int64_t *)(v497 + (int64_t)&g591) = (int64_t)&g430;
            // *(int64_t *)(v497 + (int64_t)&g592) = 7;
            // *(int32_t *)(v497 + (int64_t)&g597) = 2;
            // *(int64_t *)(v497 + (int64_t)&g601) = 0x3f8000003e4ccccd;
            // __asm_movups_94(*(int128_t *)(v497 + (int64_t)&g602), v500);
            l.v502 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v497 + (int64_t)&g603), v502);
            // *(int32_t *)(v497 + (int64_t)&g604) = 1;
            // *(int64_t *)(v497 + (int64_t)&g605) = 0x44e10000447a0000;
            // *(int64_t *)(v497 + (int64_t)&g608) = (int64_t)"0MIT-MAGIC-COOKIE-1includeascii-only.Xresources.Xdefaults`name` has too many elements";
            // *(int64_t *)(v497 + (int64_t)&g609) = 1;
            // *(int64_t *)(v497 + (int64_t)&g610) = 4;
            // *(int64_t *)(v497 + (int64_t)&g611) = 0;
            // *(int64_t *)(v497 + (int64_t)&g612) = (int64_t)&g431;
            // *(int64_t *)(v497 + (int64_t)&g613) = 10;
            // *(int64_t *)(v497 + (int64_t)&g614) = 0x4080000040000000;
            // *(int64_t *)(v497 + (int64_t)&g615) = 0x100000000;
            // *(int32_t *)(v497 + (int64_t)&g616) = 1;
            // *(int64_t *)(v497 + (int64_t)&g617) = 0x457a0000457a0000;
            l.v503 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v497 + (int64_t)&g618), v503);
            l.v504 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v497 + (int64_t)&g619), v504);
            // *(int64_t *)(v497 + (int64_t)&g620) = 0;
            // *(int32_t *)(v497 + (int64_t)&g621) = 1;
            // *(int64_t *)(v497 + (int64_t)&g622) = 0x43fa000043960000;
            l.mem10 = vec![0u8; (0_i64 as usize).min(65536)];
            l.v494 = ((l.v501 as i64) as i128);
            l.v491 = l.v497;
            return Some(if l.mem10.is_empty() { 458 } else { 460 });
        }
        458 => {
            return Some(472);
        }
        459 => {
            return Some(470);
        }
        460 => {
            l.v505 = (l.v4.wrapping_add(88_i64));
            // *v505 = v364;
            l.mem11 = vec![0u8; (6_i64 as usize).min(65536)];
            return Some(if l.mem11.is_empty() { 461 } else { 463 });
        }
        461 => {
            return Some(415);
        }
        462 => {
            return Some(469);
        }
        463 => {
            l.v506 = (l.mem10.len() as i64);
            l.v507 = (l.mem11.len() as i64);
            // field: Material::emissive ([f32; 4] @ +16)
            l.v508 = (l.v4.wrapping_add(16_i64));
            // *v508 = *v508 + 1;
            l.v509 = (l.v4.wrapping_add(496_i64));
            // *v509 = v365 + 4;
            l.v510 = (l.v4.wrapping_add(504_i64));
            // *v510 = v365 + 5;
            l.v511 = (l.v4.wrapping_add(512_i64));
            // *v511 = v365 + 6;
            l.v512 = (l.v4.wrapping_add(520_i64));
            // *v512 = v365 + 7;
            l.v513 = (l.v4.wrapping_add(536_i64));
            // *v513 = v365 + 8;
            l.v514 = (l.v4.wrapping_add(552_i64));
            // *v514 = v365 + 9;
            l.v515 = (l.v4.wrapping_add(560_i64));
            // *v515 = v365 + 10;
            l.v516 = (l.v4.wrapping_add(568_i64));
            // *v516 = v365 + 11;
            l.v517 = (0_i64 as i128);
            l.v518 = (l.v4.wrapping_add(528_i64));
            // *v518 = v365 + 18;
            l.v519 = (l.v4.wrapping_add(544_i64));
            // *v519 = v365 + 19;
            // *mem10 = 1;
            // *(int64_t *)(v506 + 8) = 0;
            // field: Material::emissive ([f32; 4] @ +16) | *(int64_t *)(v506 + 16) = 2;
            // *(int64_t *)(v506 + (int64_t)&g621) = -1;
            // *(int32_t *)(v506 + (int64_t)&g625) = 0;
            // *(int32_t *)(v506 + (int64_t)&g626) = 0;
            // *(int32_t *)(v506 + (int64_t)&g628) = 0;
            // *(int32_t *)(v506 + (int64_t)&g629) = 0;
            // *(int64_t *)(v506 + (int64_t)&g630) = 0x40400000;
            // *(int32_t *)(v506 + (int64_t)&g634) = 2;
            // *(int32_t *)(v506 + (int64_t)&g635) = 120;
            l.v520 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v506 + (int64_t)&g636), v520);
            l.v521 = 0_i64;
            // *(int64_t *)(v506 + (int64_t)&g640) = v521;
            // *(int64_t *)(v506 + (int64_t)&g641) = 0;
            // *(char *)(v506 + (int64_t)&g643) = 0;
            // *(int16_t *)(v506 + (int64_t)&g644) = 513;
            // *(char *)(v506 + (int64_t)&g645) = 0;
            // *(int64_t *)(v506 + (int64_t)&g646) = 0;
            // *(int64_t *)(v506 + (int64_t)&g648) = 2;
            // *(int64_t *)(v506 + (int64_t)&g741) = -1;
            // *(int32_t *)(v506 + (int64_t)&g743) = 0;
            // *(int32_t *)(v506 + (int64_t)&g744) = 0;
            // *(int32_t *)(v506 + (int64_t)&g746) = 0;
            // *(int32_t *)(v506 + (int64_t)&g747) = 0;
            // *(int64_t *)(v506 + (int64_t)&g748) = 0x13cf5c28f;
            l.v522 = 0_i64;
            // *(int64_t *)(v506 + (int64_t)&g749) = v522;
            // *(int64_t *)(v506 + (int64_t)&g750) = 0x3d4ccccd00000001;
            // *(int32_t *)(v506 + (int64_t)&g751) = 120;
            l.v523 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v506 + (int64_t)&g752), v523);
            l.v524 = (0_i64 as i128);
            // *(int64_t *)(v506 + (int64_t)&g754) = __asm_movsd_103(v524);
            // *(int32_t *)(v506 + (int64_t)&g756) = 0;
            // *(int64_t *)(v506 + (int64_t)&g757) = -0xfdfefffffffeff;
            // *(int64_t *)(v506 + (int64_t)&g758) = 0;
            // *(int64_t *)(v506 + (int64_t)&g760) = 2;
            // *(int64_t *)(v506 + (int64_t)&g833) = -1;
            // *(int32_t *)(v506 + (int64_t)&g834) = 0;
            // *(int32_t *)(v506 + (int64_t)&g835) = 0;
            // *(int32_t *)(v506 + (int64_t)&g836) = 0;
            // *(int32_t *)(v506 + (int64_t)&g837) = 0;
            // *(int64_t *)(v506 + (int64_t)&g838) = 0x13cf5c28f;
            l.v525 = (l.v4.wrapping_add(488_i64));
            // field: MeshIn::flags (u32 @ +20) | *v525 = v365 + 20;
            l.v526 = 0_i64;
            // *(int64_t *)(v506 + (int64_t)&g839) = v526;
            // *(int64_t *)(v506 + (int64_t)&g840) = 0x3d4ccccd00000001;
            // *(int32_t *)(v506 + (int64_t)&g841) = 120;
            l.v527 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v506 + (int64_t)&g842), v527);
            // __asm_xorps(v527, v527);
            l.v528 = (0_i64 as i128);
            // field: Frame::casc (Vec<vec4<f32> @ +464)
            l.v529 = (l.v4.wrapping_add(464_i64));
            // *v529 = v365 + 21;
            // field: Frame::lights (array<Light @ +480)
            l.v530 = (l.v4.wrapping_add(480_i64));
            // *v530 = v365 + 22;
            // *(int64_t *)(v506 + (int64_t)&g843) = __asm_movsd_103(v524);
            // *(int32_t *)(v506 + (int64_t)&g844) = 0;
            // *(int64_t *)(v506 + (int64_t)&g845) = -0xfdfefffffffeff;
            l.v531 = (l.v4.wrapping_add(472_i64));
            // *v531 = v365 + 23;
            // *(int16_t *)(v507 + 4) = (int16_t)"errorPKc";
            // *(int32_t *)mem11 = 0x776f6e73;
            // *(int64_t *)(v506 + (int64_t)&g846) = 1;
            // *(int64_t *)(v506 + (int64_t)&g847) = 0;
            // *(int64_t *)(v506 + (int64_t)&g848) = 2;
            // *(int64_t *)(v506 + (int64_t)&g31) = 6;
            // *(int64_t *)(v506 + (int64_t)&g32) = v507;
            // *(int64_t *)(v506 + (int64_t)&g33) = 6;
            // *(int32_t *)(v506 + (int64_t)&g34) = 0;
            // *(int32_t *)(v506 + (int64_t)&g35) = 0;
            // *(int32_t *)(v506 + (int64_t)&g37) = 0;
            // *(int32_t *)(v506 + (int64_t)&g38) = 0;
            // *(int64_t *)(v506 + (int64_t)&g39) = 0x13f000000;
            // *(int32_t *)(v506 + (int64_t)&g40) = 0x3f800000;
            // *(int32_t *)(v506 + (int64_t)&g41) = 2;
            // *(int32_t *)(v506 + (int64_t)&g42) = 120;
            l.v532 = (0_i64 as i128);
            // *(int64_t *)(v506 + (int64_t)&g43) = __asm_movsd_103(v532);
            // *(int32_t *)(v506 + (int64_t)&g44) = 0x3fc00000;
            // *(int64_t *)(v506 + (int64_t)&g45) = 0x3f8000003f800000;
            // *(int64_t *)(v506 + (int64_t)&g46) = 0x3f800000;
            // *(int64_t *)(v506 + (int64_t)&g47) = 0x102000000010000;
            l.v533 = (l.v4.wrapping_add(424_i64));
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24) | *v533 = v365 + 24;
            l.v534 = 0_i64;
            l.v535 = (l.v4.wrapping_add(140_i64));
            // *v535 = (int32_t)v534;
            l.v536 = (0_i64 as i8);
            // field: Frame::hemi_ground ([f32; 4] @ +432)
            l.v537 = (l.v4.wrapping_add(432_i64));
            // *v537 = v365 + 25;
            l.v538 = (l.v4.wrapping_add(600_i64));
            // *v538 = v365 + 26;
            l.v539 = (l.v4.wrapping_add(440_i64));
            // *v539 = v365 + 42;
            // field: Frame::viewport ([f32; 4] @ +448)
            l.v540 = (l.v4.wrapping_add(448_i64));
            // *v540 = v365 + 43;
            l.v541 = (l.v4.wrapping_add(456_i64));
            // field: CSurf::has_normal (bool @ +44) | *v541 = v365 + 44;
            // field: MeshOut::flags (u32 @ +36)
            l.v542 = (l.v365.wrapping_add(36_i64));
            l.v543 = (l.v365.wrapping_add(35_i64));
            l.v544 = (l.v4.wrapping_add(616_i64));
            // *v544 = v365 + 31;
            l.v545 = (l.v4.wrapping_add(608_i64));
            // *v545 = v365 + 30;
            l.v546 = (l.v4.wrapping_add(592_i64));
            // *v546 = v365 + 29;
            l.v547 = (l.v4.wrapping_add(584_i64));
            // *v547 = v365 + 28;
            l.v548 = (l.v4.wrapping_add(576_i64));
            // *v548 = v365 + 27;
            // field: SceneNode::has_children (bool @ +416)
            l.v549 = (l.v4.wrapping_add(416_i64));
            // *v549 = v365 + 17;
            l.v550 = (l.v4.wrapping_add(408_i64));
            // field: Material::emissive ([f32; 4] @ +16) | *v550 = v365 + 16;
            // field: Frame::misc2 ([f32; 4] @ +400)
            l.v551 = (l.v4.wrapping_add(400_i64));
            // *v551 = v365 + 15;
            l.v552 = (l.v4.wrapping_add(392_i64));
            // *v552 = v365 + 14;
            // field: Frame::misc ([f32; 4] @ +384)
            l.v553 = (l.v4.wrapping_add(384_i64));
            // *v553 = v365 + 13;
            l.v554 = (l.v4.wrapping_add(376_i64));
            // *v554 = v365 + 12;
            // field: Frame::clip ([f32; 4] @ +368)
            l.v555 = (l.v4.wrapping_add(368_i64));
            // *v555 = v365 + 3;
            l.v556 = (l.v4.wrapping_add(360_i64));
            // *v556 = v365 + 2;
            // field: Frame::shadow ([f32; 4] @ +352)
            l.v557 = (l.v4.wrapping_add(352_i64));
            // *v557 = v365 + 1;
            l.v558 = (l.v4.wrapping_add(696_i64));
            // *v558 = v365 + 41;
            l.v559 = (l.v4.wrapping_add(688_i64));
            // *v559 = v365 + 40;
            l.v560 = (l.v4.wrapping_add(680_i64));
            // *v560 = v365 + 39;
            l.v561 = (l.v4.wrapping_add(672_i64));
            // *v561 = v365 + 38;
            l.v562 = (l.v4.wrapping_add(664_i64));
            // *v562 = v365 + 37;
            l.v563 = (l.v4.wrapping_add(656_i64));
            // *v563 = v542;
            l.v564 = (l.v4.wrapping_add(648_i64));
            // *v564 = v543;
            l.v565 = (l.v4.wrapping_add(640_i64));
            // *v565 = v365 + 34;
            l.v566 = (l.v4.wrapping_add(632_i64));
            // *v566 = v365 + 33;
            l.v567 = (l.v4.wrapping_add(624_i64));
            // field: Material::uv0 ([f32; 4] @ +32) | *v567 = v365 + 32;
            return Some(if ((l.v536 as i64) != 1_i64) { 464 } else { 466 });
        }
        464 => {
            return Some(474);
        }
        465 => {
            return Some(468);
        }
        466 => {
            l.v568 = 0_i64;
            // *v374 = __readfsqword(-16);
            l.v467 = l.v508;
            l.v466 = l.v535;
            l.v465 = l.v558;
            l.v464 = l.v559;
            l.v463 = l.v560;
            l.v462 = l.v561;
            l.v461 = l.v562;
            l.v460 = l.v563;
            l.v459 = l.v564;
            l.v458 = l.v565;
            l.v457 = l.v566;
            l.v456 = l.v567;
            l.v455 = l.v544;
            l.v454 = l.v545;
            l.v453 = l.v546;
            l.v452 = l.v547;
            l.v451 = l.v548;
            l.v450 = l.v538;
            l.v449 = l.v541;
            l.v448 = l.v540;
            l.v447 = l.v539;
            l.v446 = l.v537;
            l.v445 = l.v533;
            l.v444 = l.v531;
            l.v443 = l.v530;
            l.v442 = l.v529;
            l.v441 = l.v525;
            l.v487 = l.v519;
            l.v486 = l.v518;
            l.v485 = l.v549;
            l.v484 = l.v550;
            l.v483 = l.v551;
            l.v482 = l.v552;
            l.v481 = l.v553;
            l.v480 = l.v554;
            l.v479 = l.v516;
            l.v478 = l.v515;
            l.v477 = l.v514;
            l.v476 = l.v513;
            l.v475 = l.v512;
            l.v474 = l.v511;
            l.v473 = l.v510;
            l.v472 = l.v509;
            l.v471 = l.v555;
            l.v470 = l.v556;
            l.v469 = l.v557;
            l.v468 = l.v505;
            l.v495 = ((l.v532 as i64) as i128);
            l.v493 = l.v568;
            l.v492 = l.v497;
            l.v490 = l.v506;
            l.v488 = l.v542;
            l.v489 = l.v543;
            return Some(476);
        }
        467 => {
            return Some(468);
        }
        468 => {
            return Some(469);
        }
        469 => {
            return Some(470);
        }
        470 => {
            return Some(471);
        }
        471 => {
            return Some(472);
        }
        472 => {
            panic!("allocation failed");
            return Some(474);
        }
        473 => {
            return Some(474);
        }
        474 => {
            l.v569 = 4898227545852739584_i64;
            l.v570 = 0_i64;
            // *v374 = v569;
            // __writefsqword(-16, v569);
            // __writefsbyte(-8, 1);
            // field: Material::emissive ([f32; 4] @ +16)
            l.v467 = (l.v4.wrapping_add(16_i64));
            l.v466 = (l.v4.wrapping_add(140_i64));
            l.v465 = (l.v4.wrapping_add(696_i64));
            l.v464 = (l.v4.wrapping_add(688_i64));
            l.v463 = (l.v4.wrapping_add(680_i64));
            l.v462 = (l.v4.wrapping_add(672_i64));
            l.v461 = (l.v4.wrapping_add(664_i64));
            l.v460 = (l.v4.wrapping_add(656_i64));
            l.v459 = (l.v4.wrapping_add(648_i64));
            l.v458 = (l.v4.wrapping_add(640_i64));
            l.v457 = (l.v4.wrapping_add(632_i64));
            l.v456 = (l.v4.wrapping_add(624_i64));
            l.v455 = (l.v4.wrapping_add(616_i64));
            l.v454 = (l.v4.wrapping_add(608_i64));
            l.v453 = (l.v4.wrapping_add(592_i64));
            l.v452 = (l.v4.wrapping_add(584_i64));
            l.v451 = (l.v4.wrapping_add(576_i64));
            l.v450 = (l.v4.wrapping_add(600_i64));
            l.v449 = (l.v4.wrapping_add(456_i64));
            // field: Frame::viewport ([f32; 4] @ +448)
            l.v448 = (l.v4.wrapping_add(448_i64));
            l.v447 = (l.v4.wrapping_add(440_i64));
            // field: Frame::hemi_ground ([f32; 4] @ +432)
            l.v446 = (l.v4.wrapping_add(432_i64));
            l.v445 = (l.v4.wrapping_add(424_i64));
            l.v444 = (l.v4.wrapping_add(472_i64));
            // field: Frame::lights (array<Light @ +480)
            l.v443 = (l.v4.wrapping_add(480_i64));
            // field: Frame::casc (Vec<vec4<f32> @ +464)
            l.v442 = (l.v4.wrapping_add(464_i64));
            l.v441 = (l.v4.wrapping_add(488_i64));
            l.v487 = (l.v4.wrapping_add(544_i64));
            l.v486 = (l.v4.wrapping_add(528_i64));
            // field: SceneNode::has_children (bool @ +416)
            l.v485 = (l.v4.wrapping_add(416_i64));
            l.v484 = (l.v4.wrapping_add(408_i64));
            // field: Frame::misc2 ([f32; 4] @ +400)
            l.v483 = (l.v4.wrapping_add(400_i64));
            l.v482 = (l.v4.wrapping_add(392_i64));
            // field: Frame::misc ([f32; 4] @ +384)
            l.v481 = (l.v4.wrapping_add(384_i64));
            l.v480 = (l.v4.wrapping_add(376_i64));
            l.v479 = (l.v4.wrapping_add(568_i64));
            l.v478 = (l.v4.wrapping_add(560_i64));
            l.v477 = (l.v4.wrapping_add(552_i64));
            l.v476 = (l.v4.wrapping_add(536_i64));
            l.v475 = (l.v4.wrapping_add(520_i64));
            l.v474 = (l.v4.wrapping_add(512_i64));
            l.v473 = (l.v4.wrapping_add(504_i64));
            l.v472 = (l.v4.wrapping_add(496_i64));
            // field: Frame::clip ([f32; 4] @ +368)
            l.v471 = (l.v4.wrapping_add(368_i64));
            l.v470 = (l.v4.wrapping_add(360_i64));
            // field: Frame::shadow ([f32; 4] @ +352)
            l.v469 = (l.v4.wrapping_add(352_i64));
            l.v468 = (l.v4.wrapping_add(88_i64));
            l.v495 = ((l.v494 as i64) as i128);
            l.v493 = l.v570;
            l.v492 = l.v491;
            l.v490 = l.v367;
            l.v488 = 0_i64;
            l.v489 = l.v366;
            return Some(476);
        }
        475 => {
            return Some(476);
        }
        476 => {
            l.v571 = l.v489;
            l.v572 = l.v488;
            l.v573 = ((l.v495 as i64) as i128);
            l.v574 = 0_i64;
            l.v575 = (l.v4.wrapping_add(704_i64));
            // *v575 = v493;
            l.v576 = (l.v4.wrapping_add(712_i64));
            // *v576 = v493 + 1;
            // *(int16_t *)(v4 + (int64_t)"pe_infoE") = 257;
            // *(int32_t *)(v4 + (int64_t)"n_type_infoE") = 0x1010101;
            l.v577 = (0_i64 as i128);
            l.v578 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)"ingIcSt11char_traitsIcESaIcEE7compareEPKc") = (int128_t)v578;
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)"aIcEE7compareEPKc"), v577);
            l.v579 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)"__throw_length_errorPKc") = (int128_t)v579;
            l.v580 = (0_i64 as i128);
            // __asm_movups_94(v580, v577);
            l.v581 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)"ingIcSt11char_traitsIcESaIcEE9_M_assignERKS4_") = (int128_t)v581;
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)"aIcEE9_M_assignERKS4_"), v577);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)"tsIcESaIcEE9_M_appendEPKcm"), v577);
            // *(int64_t *)(v4 + (int64_t)"ppendEPKcm") = 0;
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)"t9exception"), v577);
            // *(int64_t *)(v4 + (int64_t)"v120__function_type_infoE") = 0;
            // *(int32_t *)(v4 + (int64_t)"nction_type_infoE") = 0;
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)"acquire"), v577);
            // *v468 = v493 + 2;
            l.v582 = (0_i64 as i128);
            l.v583 = 0_i64;
            l.v584 = (l.v4.wrapping_add(136_i64));
            // *v584 = (int32_t)v583;
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v585 = (l.v4.wrapping_add(32_i64));
            // __asm_xorps(v582, v582);
            l.v586 = 0_i64;
            // field: CVert::ii (u32 @ +132)
            l.v587 = (l.v4.wrapping_add(132_i64));
            // *v587 = (int32_t)v586;
            l.v588 = (l.v4.wrapping_add(720_i64));
            // *v588 = v493 + 3;
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g822), v577);
            // *(int64_t *)(v4 + (int64_t)&g823) = 0;
            l.v589 = (l.v4.wrapping_add(728_i64));
            // *v589 = v493 + 4;
            // __writefsqword(-24, v493 + 5);
            l.v590 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g815) = (int128_t)v590;
            // *(int64_t *)(v4 + (int64_t)&g816) = 0;
            l.v591 = 0_i64;
            l.v592 = 0_i64;
            // *v592 = (int128_t)v591;
            l.v593 = (0_i64 as i128);
            l.v594 = 0_i64;
            l.v595 = 0_i64;
            // *v595 = (int128_t)v594;
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g821), v577);
            l.v596 = 0_i64;
            l.v597 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g827) = (int128_t)v597;
            l.v598 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g826) = (int128_t)v598;
            l.v599 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g825) = (int128_t)v599;
            l.v600 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g824) = (int128_t)v600;
            // *(int64_t *)(v4 + (int64_t)&g828) = 0;
            // memcpy: memcpy((int64_t *)v596, v371, (int32_t)&g639);
            l.v601 = 0_i64;
            // memcpy: memcpy((int64_t *)v601, v380, 720);
            // *(int64_t *)(v4 + (int64_t)"arams_set_access") = 2;
            // *(int64_t *)(v4 + (int64_t)"t_access") = v574;
            // *(int64_t *)(v4 + (int64_t)&g576) = 2;
            // *(int64_t *)(v4 + (int64_t)&g461) = 0;
            // *(int64_t *)(v4 + (int64_t)&g462) = 4;
            l.v602 = (0_i64 as i128);
            l.v603 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g463) = (int128_t)v603;
            // *(int64_t *)(v4 + (int64_t)&g464) = 4;
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g465), v602);
            // *(int64_t *)(v4 + (int64_t)&g466) = 4;
            l.v604 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g467) = (int128_t)v604;
            l.v605 = (0_i64 as i128);
            // *(int64_t *)(v4 + (int64_t)&g468) = 4;
            l.v606 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g469), v606);
            // *(int64_t *)(v4 + (int64_t)&g470) = 4;
            l.v607 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g471) = (int128_t)v607;
            // *(int64_t *)(v4 + (int64_t)&g472) = 8;
            l.v608 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g473), v608);
            // *(int64_t *)(v4 + (int64_t)&g474) = 16;
            l.v609 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g475) = (int128_t)v609;
            // *(int64_t *)(v4 + (int64_t)&g476) = 16;
            l.v610 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g477), v610);
            // *(int64_t *)(v4 + (int64_t)&g478) = 4;
            l.v611 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)L", ") = (int128_t)v611;
            // *(int64_t *)(v4 + (int64_t)&g479) = 1;
            l.v612 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g480) = (int128_t)v612;
            // *(int64_t *)(v4 + (int64_t)&g481) = 1;
            l.v613 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g482) = (int128_t)v613;
            // *(int64_t *)(v4 + (int64_t)&g483) = 4;
            // *(int64_t *)(v4 + (int64_t)&g484) = 0;
            // *(int64_t *)(v4 + (int64_t)&g485) = -1;
            // *(int32_t *)(v4 + (int64_t)&g487) = -1;
            // *(int32_t *)(v4 + (int64_t)&g488) = -1;
            // *(int32_t *)(v4 + (int64_t)&g491) = -1;
            // *(int32_t *)(v4 + (int64_t)&g500) = -1;
            // *(int32_t *)(v4 + (int64_t)&g501) = -1;
            // *(int64_t *)(v4 + (int64_t)"device_get_syspath") = -1;
            // field: Material::grad2 ([f32; 4] @ +160) | *(int64_t *)(v4 + (int64_t)"et_syspath") = *(int64_t *)(v4 + 160);
            // *(char *)(v4 + (int64_t)"th") = *(char *)(v4 + 168);
            // *(int32_t *)(v4 + (int64_t)"dev_monitor_filter_add_match_subsystem_devtype") = 0;
            l.v614 = 0_i64;
            // *(int64_t *)(v4 + (int64_t)"monitor_filter_add_match_subsystem_devtype") = v614;
            l.v615 = 0_i64;
            // *(int64_t *)(v4 + (int64_t)"filter_add_match_subsystem_devtype") = v615;
            // *(int64_t *)(v4 + (int64_t)"dd_match_subsystem_devtype") = (int64_t)"sincosf";
            // *(int32_t *)(v4 + (int64_t)"_subsystem_devtype") = 72;
            // *(int64_t *)(v4 + (int64_t)"em_devtype") = (int64_t)"kr-framekr-oceanfontSize\t";
            // *(int64_t *)(v4 + (int64_t)"pe") = 8;
            // *(int64_t *)(v4 + (int64_t)"list_entry_get_name") = (int64_t)"sincosf";
            // *(int32_t *)(v4 + (int64_t)"ry_get_name") = 72;
            l.v616 = 0_i64;
            // *(int64_t *)(v4 + (int64_t)"ame") = v616;
            l.v617 = 0_i64;
            // *(int64_t *)(v4 + (int64_t)"_unref") = v617;
            // *(int64_t *)(v4 + (int64_t)"dev_enumerate_unref") = (int64_t)&g1;
            // *(int32_t *)(v4 + (int64_t)"erate_unref") = 72;
            // *(int64_t *)(v4 + (int64_t)"ref") = (int64_t)"kr-instanceskr-particleskr-pointstxtfTcustom_#nfreticles/reticle_0";
            // *(int64_t *)(v4 + (int64_t)"_device_unref") = 12;
            // *(int64_t *)(v4 + (int64_t)"unref") = (int64_t)&g1;
            // *(int32_t *)(v4 + (int64_t)"ev_monitor_receive_device") = 72;
            l.v618 = 0_i64;
            // *(int64_t *)(v4 + (int64_t)"or_receive_device") = v618;
            l.v619 = 0_i64;
            // *(int64_t *)(v4 + (int64_t)"ve_device") = v619;
            // *(int64_t *)(v4 + (int64_t)&g504) = (int64_t)&g703;
            // *(int32_t *)(v4 + (int64_t)"onitor_new_from_netlink") = 72;
            // *(int64_t *)(v4 + (int64_t)"ew_from_netlink") = (int64_t)&g332;
            // *(int64_t *)(v4 + (int64_t)"netlink") = 8;
            // *(int64_t *)(v4 + (int64_t)"udev_monitor_get_fd") = (int64_t)&g703;
            // *(int32_t *)(v4 + (int64_t)"itor_get_fd") = 72;
            l.v620 = 0_i64;
            // *(int64_t *)(v4 + (int64_t)"_fd") = v620;
            l.v621 = 0_i64;
            // *(int64_t *)(v4 + (int64_t)"_enumerate_get_list_entry") = v621;
            // *(int64_t *)(v4 + (int64_t)"te_get_list_entry") = (int64_t)&g800;
            // *(int32_t *)(v4 + (int64_t)"ist_entry") = 40;
            // *(int64_t *)(v4 + (int64_t)&g505) = (int64_t)"kr-particleskr-pointstxtfTcustom_#nfreticles/reticle_0";
            // *(int64_t *)(v4 + (int64_t)"evice_get_property_value") = 12;
            // *(int64_t *)(v4 + (int64_t)"t_property_value") = (int64_t)&g800;
            // *(int32_t *)(v4 + (int64_t)"ty_value") = 40;
            l.v622 = 0_i64;
            // *(int64_t *)(v4 + (int64_t)&g506) = v622;
            l.v623 = 0_i64;
            // *(int64_t *)(v4 + (int64_t)"umerate_add_match_subsystem") = v623;
            // *(int64_t *)(v4 + (int64_t)"add_match_subsystem") = (int64_t)"sincosf";
            // *(int32_t *)(v4 + (int64_t)"h_subsystem") = 40;
            // *(int64_t *)(v4 + (int64_t)"tem") = (int64_t)"kr-pointstxtfTcustom_#nfreticles/reticle_0";
            // *(int64_t *)(v4 + (int64_t)"_device_new_from_syspath") = 9;
            // *(int64_t *)(v4 + (int64_t)"new_from_syspath") = (int64_t)"sincosf";
            // *(int32_t *)(v4 + (int64_t)"_syspath") = 40;
            l.v624 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g507) = (int128_t)v624;
            // *(int64_t *)(v4 + (int64_t)"_devnode") = 0;
            l.v625 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g508), v625);
            // *(int64_t *)(v4 + (int64_t)"add_match_property") = 0;
            // *(int64_t *)(v4 + (int64_t)"ty") = 0;
            // *(int64_t *)(v4 + (int64_t)"enumerate_scan_devices") = -1;
            // *(int32_t *)(v4 + (int64_t)"e_scan_devices") = -1;
            // *(int64_t *)(v4 + (int64_t)"evices") = 0;
            // *(char *)(v4 + (int64_t)"ZNKSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEE7compareEPKc") = 0;
            // *(int32_t *)(v4 + (int64_t)"nels") = 0;
            // __asm_movlps(*(int64_t *)(v4 + (int64_t)&g579), __asm_movss(0x3f800000));
            // *(int32_t *)(v4 + (int64_t)"_sw_params_set_tstamp_mode") = 0x1000002;
            // *(int16_t *)(v4 + (int64_t)"params_set_tstamp_mode") = 256;
            // *(char *)(v4 + (int64_t)"rams_set_tstamp_mode") = 0;
            // *(int64_t *)(v4 + (int64_t)&g5) = 0;
            // *(int64_t *)(v4 + (int64_t)&g6) = 0;
            // *(int64_t *)(v4 + (int64_t)&g7) = 1;
            // *(int64_t *)(v4 + (int64_t)&g8) = 0;
            l.v626 = 0_i64;
            l.v627 = l.v626;
            // *v627 = -1;
            l.v628 = 0_i64;
            // *v628 = 0;
            l.v629 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g13), v629);
            // *(int16_t *)(v4 + (int64_t)&g14) = 0;
            // *(int64_t *)(v4 + (int64_t)&g15) = 0;
            // *(int64_t *)(v4 + (int64_t)&g16) = 1;
            // *(int64_t *)(v4 + (int64_t)&g17) = 0;
            l.v630 = 0_i64;
            l.v631 = l.v630;
            // *v631 = -1;
            l.v632 = 0_i64;
            // *v632 = 0;
            l.v633 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g22), v633);
            // *(int16_t *)(v4 + (int64_t)&g23) = 0;
            // *(int64_t *)(v4 + (int64_t)"5\v") = 0;
            // *(int64_t *)(v4 + (int64_t)&g24) = 8;
            // *(int64_t *)(v4 + (int64_t)&g25) = 0;
            l.v634 = (0_i64 as i128);
            l.v635 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g27) = (int128_t)v635;
            l.v636 = (0_i64 as i128);
            l.v637 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g26) = (int128_t)v637;
            // *(int64_t *)(v4 + (int64_t)&g28) = v365;
            // *(int64_t *)(v4 + (int64_t)&g29) = v363;
            l.v638 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g30) = (int128_t)v638;
            l.v639 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g32) = (int128_t)v639;
            // *(int64_t *)(v4 + (int64_t)&g34) = *v469;
            // *(int64_t *)(v4 + (int64_t)&g35) = v363;
            l.v640 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g36) = (int128_t)v640;
            l.v641 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g38) = (int128_t)v641;
            // *(int64_t *)(v4 + (int64_t)&g40) = *v470;
            // *(int64_t *)(v4 + (int64_t)&g41) = v363;
            l.v642 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g45) = (int128_t)v642;
            l.v643 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g42) = (int128_t)v643;
            // *(int64_t *)(v4 + (int64_t)&g47) = *v471;
            // *(int64_t *)(v4 + (int64_t)&g48) = v363;
            // *(int64_t *)(v4 + (int64_t)">\f") = 0;
            // *(int32_t *)(v4 + (int64_t)&g49) = 0;
            // *(int32_t *)(v4 + (int64_t)&g50) = 0;
            // *(int32_t *)(v4 + (int64_t)&g51) = 0;
            // *(int32_t *)(v4 + (int64_t)&g52) = 0;
            // *(int32_t *)(v4 + (int64_t)&g53) = 2;
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g62), __asm_movups(*v401));
            l.v644 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g60), v644);
            l.v645 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g58), v645);
            l.v646 = (0_i64 as i128);
            l.v647 = (0_i64 as i128);
            l.v648 = (0_i64 as i128);
            l.v649 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g57), v649);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g56), v648);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g55), v647);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g54), v646);
            // *(int64_t *)(v4 + (int64_t)&g63) = *v472;
            // *(int64_t *)(v4 + (int64_t)&g64) = v363;
            l.v650 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g65) = (int128_t)v650;
            l.v651 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g66) = (int128_t)v651;
            // *(int64_t *)(v4 + (int64_t)&g67) = *v473;
            // *(int64_t *)(v4 + (int64_t)&g68) = v363;
            l.v652 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g70) = (int128_t)v652;
            l.v653 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g69) = (int128_t)v653;
            // *(int64_t *)(v4 + (int64_t)&g71) = *v474;
            // *(int64_t *)(v4 + (int64_t)&g72) = v363;
            l.v654 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g74) = (int128_t)v654;
            l.v655 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g73) = (int128_t)v655;
            // *(int64_t *)(v4 + (int64_t)&g75) = *v475;
            // *(int64_t *)(v4 + (int64_t)&g76) = v363;
            l.v656 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g78) = (int128_t)v656;
            l.v657 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g77) = (int128_t)v657;
            // *(int64_t *)(v4 + (int64_t)&g79) = *v476;
            // *(int64_t *)(v4 + (int64_t)&g80) = v363;
            l.v658 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g82) = (int128_t)v658;
            l.v659 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g81) = (int128_t)v659;
            // *(int64_t *)(v4 + (int64_t)&g83) = *v477;
            // *(int64_t *)(v4 + (int64_t)&g84) = v363;
            l.v660 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g86) = (int128_t)v660;
            l.v661 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g85) = (int128_t)v661;
            // *(int64_t *)(v4 + (int64_t)&g87) = *v478;
            // *(int64_t *)(v4 + (int64_t)&g88) = v363;
            // *(int128_t *)(v4 + (int64_t)"V\r") = (int128_t)__asm_movdqa_93(v634);
            l.v662 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g89) = (int128_t)v662;
            // *(int64_t *)(v4 + (int64_t)&g90) = *v479;
            // *(int64_t *)(v4 + (int64_t)&g91) = v363;
            l.v663 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g93) = (int128_t)v663;
            l.v664 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g92) = (int128_t)v664;
            // *(int64_t *)(v4 + (int64_t)&g94) = *v480;
            // *(int64_t *)(v4 + (int64_t)&g95) = v363;
            l.v665 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g97) = (int128_t)v665;
            l.v666 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g96) = (int128_t)v666;
            // *(int64_t *)(v4 + (int64_t)&g98) = *v481;
            // *(int64_t *)(v4 + (int64_t)&g99) = v363;
            l.v667 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g101) = (int128_t)v667;
            l.v668 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g100) = (int128_t)v668;
            // *(int64_t *)(v4 + (int64_t)&g102) = *v482;
            // *(int64_t *)(v4 + (int64_t)&g103) = v363;
            l.v669 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g105) = (int128_t)v669;
            l.v670 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g104) = (int128_t)v670;
            // *(int64_t *)(v4 + (int64_t)&g106) = *v483;
            // *(int64_t *)(v4 + (int64_t)&g107) = v363;
            l.v671 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g109) = (int128_t)v671;
            l.v672 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g108) = (int128_t)v672;
            // *(int64_t *)(v4 + (int64_t)&g110) = *v484;
            // *(int64_t *)(v4 + (int64_t)&g111) = v363;
            l.v673 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g114) = (int128_t)v673;
            l.v674 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g112) = (int128_t)v674;
            // *(int64_t *)(v4 + (int64_t)&g115) = *v485;
            // *(int64_t *)(v4 + (int64_t)&g116) = v363;
            l.v675 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g119) = (int128_t)v675;
            l.v676 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g117) = (int128_t)v676;
            // *(int64_t *)(v4 + (int64_t)&g120) = *v486;
            // *(int64_t *)(v4 + (int64_t)&g121) = v363;
            l.v677 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g123) = (int128_t)v677;
            l.v678 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g122) = (int128_t)v678;
            // *(int64_t *)(v4 + (int64_t)&g124) = *v487;
            // *(int64_t *)(v4 + (int64_t)&g125) = v363;
            l.v679 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g127) = (int128_t)v679;
            l.v680 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g126) = (int128_t)v680;
            // *(int64_t *)(v4 + (int64_t)&g128) = *v441;
            // *(int64_t *)(v4 + (int64_t)&g129) = v363;
            l.v681 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g131) = (int128_t)v681;
            l.v682 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g130) = (int128_t)v682;
            // *(int64_t *)(v4 + (int64_t)&g132) = *v442;
            // *(int64_t *)(v4 + (int64_t)&g133) = v363;
            l.v683 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g135) = (int128_t)v683;
            l.v684 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g134) = (int128_t)v684;
            // *(int64_t *)(v4 + (int64_t)&g136) = *v443;
            // *(int64_t *)(v4 + (int64_t)&g137) = v363;
            l.v685 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g139) = (int128_t)v685;
            l.v686 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g138) = (int128_t)v686;
            // *(int64_t *)(v4 + (int64_t)&g140) = *v444;
            // *(int64_t *)(v4 + (int64_t)&g141) = v363;
            l.v687 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g143) = (int128_t)v687;
            l.v688 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g142) = (int128_t)v688;
            // *(int64_t *)(v4 + (int64_t)&g144) = *v445;
            // *(int64_t *)(v4 + (int64_t)&g145) = v363;
            l.v689 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g148) = (int128_t)v689;
            l.v690 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g147) = (int128_t)v690;
            // *(int64_t *)(v4 + (int64_t)&g149) = *v446;
            // *(int64_t *)(v4 + (int64_t)&g150) = v363;
            l.v691 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g153) = (int128_t)v691;
            l.v692 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g151) = (int128_t)v692;
            // *(int64_t *)(v4 + (int64_t)&g155) = *v447;
            // *(int64_t *)(v4 + (int64_t)&g156) = v363;
            l.v693 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g158) = (int128_t)v693;
            l.v694 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g157) = (int128_t)v694;
            // *(int64_t *)(v4 + (int64_t)&g159) = *v448;
            // *(int64_t *)(v4 + (int64_t)&g160) = v363;
            l.v695 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g162) = (int128_t)v695;
            l.v696 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g161) = (int128_t)v696;
            // *(int64_t *)(v4 + (int64_t)&g163) = *v449;
            // *(int64_t *)(v4 + (int64_t)&g164) = v363;
            l.v697 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g170) = (int128_t)v697;
            l.v698 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g168) = (int128_t)v698;
            l.v699 = (0_i64 as i128);
            l.v700 = (0_i64 as i128);
            l.v701 = (0_i64 as i128);
            l.v702 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g167) = (int128_t)v702;
            l.v703 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g166) = (int128_t)v703;
            // *(int128_t *)(v4 + (int64_t)";\r") = (int128_t)__asm_movaps_92(v700);
            l.v704 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g165) = (int128_t)v704;
            // *(int64_t *)(v4 + (int64_t)&g171) = 0;
            // *(int64_t *)(v4 + (int64_t)&g173) = 1;
            // *(int64_t *)(v4 + (int64_t)&g174) = *(int64_t *)(v4 + 760);
            // *(int64_t *)(v4 + (int64_t)&g175) = 1;
            // *(int64_t *)(v4 + (int64_t)&g176) = 1;
            // *(int64_t *)(v4 + (int64_t)&g177) = *(int64_t *)(v4 + 752);
            // *(int64_t *)(v4 + (int64_t)&g178) = 1;
            // *(int64_t *)(v4 + (int64_t)&g179) = 1;
            // *(int64_t *)(v4 + (int64_t)"'\v") = *(int64_t *)(v4 + 744);
            // *(int64_t *)(v4 + (int64_t)&g180) = 1;
            // *(int64_t *)(v4 + (int64_t)&g181) = 1;
            // *(int64_t *)(v4 + (int64_t)&g182) = *(int64_t *)(v4 + 832);
            // *(int64_t *)(v4 + (int64_t)&g183) = 1;
            // *(int64_t *)(v4 + (int64_t)&g184) = 1;
            // *(int64_t *)(v4 + (int64_t)"-\r") = *(int64_t *)(v4 + 824);
            // *(int64_t *)(v4 + (int64_t)&g185) = 1;
            // *(int64_t *)(v4 + (int64_t)&g186) = 1;
            // *(int64_t *)(v4 + (int64_t)&g187) = *(int64_t *)(v4 + 816);
            // *(int64_t *)(v4 + (int64_t)&g188) = 1;
            // *(int64_t *)(v4 + (int64_t)&g189) = 1;
            // *(int64_t *)(v4 + (int64_t)&g190) = *(int64_t *)(v4 + 808);
            // *(int64_t *)(v4 + (int64_t)&g191) = 1;
            // *(int64_t *)(v4 + (int64_t)&g192) = 1;
            // *(int64_t *)(v4 + (int64_t)&g193) = *(int64_t *)(v4 + 800);
            // *(int64_t *)(v4 + (int64_t)&g194) = 1;
            // *(int64_t *)(v4 + (int64_t)&g195) = 1;
            // *(int64_t *)(v4 + (int64_t)&g196) = *(int64_t *)(v4 + 792);
            // *(int64_t *)(v4 + (int64_t)&g197) = 1;
            // *(int64_t *)(v4 + (int64_t)&g198) = 1;
            // *(int64_t *)(v4 + (int64_t)&g199) = *(int64_t *)(v4 + 784);
            // *(int64_t *)(v4 + (int64_t)&g200) = 1;
            // *(int64_t *)(v4 + (int64_t)&g201) = 1;
            // *(int64_t *)(v4 + (int64_t)&g202) = *(int64_t *)(v4 + 776);
            // *(int64_t *)(v4 + (int64_t)&g203) = 1;
            // *(int64_t *)(v4 + (int64_t)&g204) = 1;
            // *(int64_t *)(v4 + (int64_t)&g205) = *(int64_t *)(v4 + 768);
            // *(int64_t *)(v4 + (int64_t)&g206) = 1;
            // *(int64_t *)(v4 + (int64_t)&g207) = 1;
            // *(int64_t *)(v4 + (int64_t)&g208) = *(int64_t *)(v4 + 736);
            // *(int64_t *)(v4 + (int64_t)&g209) = 1;
            // *(int64_t *)(v4 + (int64_t)&g210) = 0;
            l.v705 = 0_i64;
            // *v705 = 1;
            l.v706 = 0_i64;
            l.v707 = 0_i64;
            // *(int128_t *)v707 = (int128_t)v706;
            // *(int64_t *)(v4 + (int64_t)&g213) = 4;
            l.v708 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g214) = (int128_t)v708;
            // *(int64_t *)(v4 + (int64_t)&g215) = 4;
            l.v709 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g216) = (int128_t)v709;
            // *(int64_t *)(v4 + (int64_t)&g217) = 4;
            l.v710 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g218) = (int128_t)v710;
            // *(int64_t *)(v4 + (int64_t)&g219) = 4;
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g220), __asm_movaps(*v405));
            // *(int64_t *)(v4 + (int64_t)&g221) = 4;
            l.v711 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g222) = (int128_t)v711;
            // *(int64_t *)(v4 + (int64_t)&g223) = 4;
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g224), __asm_movaps(*v409));
            // *(int64_t *)(v4 + (int64_t)&g225) = 4;
            l.v712 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g226) = (int128_t)v712;
            // *(int64_t *)(v4 + (int64_t)&g227) = 4;
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g228), __asm_movaps(*v413));
            // *(int64_t *)(v4 + (int64_t)&g229) = 8;
            l.v713 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g230) = (int128_t)v713;
            // *(int64_t *)(v4 + (int64_t)&g231) = 4;
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g232), __asm_movaps(*v417));
            // *(int64_t *)(v4 + (int64_t)&g233) = 8;
            l.v714 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g234) = (int128_t)v714;
            // *(int64_t *)(v4 + (int64_t)&g235) = 4;
            l.v715 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g236), v715);
            // *(int64_t *)(v4 + (int64_t)&g237) = 4;
            l.v716 = (0_i64 as i128);
            l.v717 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g238) = (int128_t)v717;
            // *(int64_t *)(v4 + (int64_t)&g239) = 8;
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g240), v716);
            // *(int64_t *)(v4 + (int64_t)&g241) = 4;
            l.v718 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g242) = (int128_t)v718;
            // *(int64_t *)(v4 + (int64_t)&g243) = 8;
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g244), v716);
            // *(int64_t *)(v4 + (int64_t)&g245) = 8;
            l.v719 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g246) = (int128_t)v719;
            // *(int64_t *)(v4 + (int64_t)&g247) = 8;
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g248), __asm_movaps(*v426));
            // *(int64_t *)(v4 + (int64_t)&g249) = 8;
            l.v720 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g250) = (int128_t)v720;
            // *(int64_t *)(v4 + (int64_t)&g251) = 8;
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g252), __asm_movaps(*v430));
            // *(int64_t *)(v4 + (int64_t)&g253) = 4;
            // *(int64_t *)(v4 + (int64_t)&g254) = 0;
            l.v721 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g256) = (int128_t)v721;
            l.v722 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g255) = (int128_t)v722;
            // *(int64_t *)(v4 + (int64_t)&g257) = *v450;
            // *(int64_t *)(v4 + (int64_t)&g258) = v363;
            l.v723 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g260) = (int128_t)v723;
            l.v724 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g259) = (int128_t)v724;
            // *(int64_t *)(v4 + (int64_t)&g261) = *v451;
            // *(int64_t *)(v4 + (int64_t)&g262) = v363;
            l.v725 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g264) = (int128_t)v725;
            l.v726 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g263) = (int128_t)v726;
            // *(int64_t *)(v4 + (int64_t)&g265) = *v452;
            // *(int64_t *)(v4 + (int64_t)&g266) = v363;
            l.v727 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g268) = (int128_t)v727;
            l.v728 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g267) = (int128_t)v728;
            // *(int64_t *)(v4 + (int64_t)&g269) = *v453;
            // *(int64_t *)(v4 + (int64_t)&g270) = v363;
            l.v729 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g272) = (int128_t)v729;
            l.v730 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g271) = (int128_t)v730;
            // *(int64_t *)(v4 + (int64_t)&g273) = *v454;
            // *(int64_t *)(v4 + (int64_t)&g274) = v363;
            l.v731 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g276) = (int128_t)v731;
            l.v732 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g275) = (int128_t)v732;
            // *(int64_t *)(v4 + (int64_t)&g277) = *v455;
            // *(int64_t *)(v4 + (int64_t)&g278) = v363;
            l.v733 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g280) = (int128_t)v733;
            l.v734 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g279) = (int128_t)v734;
            // *(int64_t *)(v4 + (int64_t)&g281) = *v456;
            // *(int64_t *)(v4 + (int64_t)&g282) = v363;
            l.v735 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g284) = (int128_t)v735;
            l.v736 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g283) = (int128_t)v736;
            // *(int64_t *)(v4 + (int64_t)&g285) = *v457;
            // *(int64_t *)(v4 + (int64_t)&g286) = v363;
            l.v737 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g288) = (int128_t)v737;
            l.v738 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g287) = (int128_t)v738;
            // *(int64_t *)(v4 + (int64_t)&g289) = *v458;
            // *(int64_t *)(v4 + (int64_t)&g290) = v363;
            l.v739 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g335) = (int128_t)v739;
            l.v740 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g329) = (int128_t)v740;
            // *(int64_t *)(v4 + (int64_t)&g336) = *v459;
            // *(int64_t *)(v4 + (int64_t)&g337) = v363;
            l.v741 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g344) = (int128_t)v741;
            l.v742 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g338) = (int128_t)v742;
            // *(int64_t *)(v4 + (int64_t)&g345) = *v460;
            // *(int64_t *)(v4 + (int64_t)&g346) = v363;
            l.v743 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g349) = (int128_t)v743;
            l.v744 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g347) = (int128_t)v744;
            // *(int64_t *)(v4 + (int64_t)&g351) = *v461;
            // *(int64_t *)(v4 + (int64_t)&g352) = v363;
            l.v745 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g354) = (int128_t)v745;
            l.v746 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g353) = (int128_t)v746;
            // *(int64_t *)(v4 + (int64_t)&g355) = *v462;
            // *(int64_t *)(v4 + (int64_t)&g356) = v363;
            l.v747 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g358) = (int128_t)v747;
            l.v748 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g357) = (int128_t)v748;
            // *(int64_t *)(v4 + (int64_t)")\b") = *v463;
            // *(int64_t *)(v4 + (int64_t)&g359) = v363;
            l.v749 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g361) = (int128_t)v749;
            l.v750 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g360) = (int128_t)v750;
            // *(int64_t *)(v4 + (int64_t)&g362) = *v464;
            // *(int64_t *)(v4 + (int64_t)&g363) = v363;
            l.v751 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g365) = (int128_t)v751;
            l.v752 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g364) = (int128_t)v752;
            // *(int64_t *)(v4 + (int64_t)&g366) = *v465;
            // *(int64_t *)(v4 + (int64_t)&g367) = v363;
            // *(int64_t *)(v4 + (int64_t)&g368) = 0;
            // *(int64_t *)(v4 + (int64_t)&g369) = 4;
            l.v753 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g370) = (int128_t)v753;
            // *(int64_t *)(v4 + (int64_t)&g371) = 8;
            l.v754 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g372) = (int128_t)v754;
            // *(int64_t *)(v4 + (int64_t)&g373) = 1;
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g374), __asm_movaps(*v436));
            // *(int64_t *)(v4 + (int64_t)&g375) = 4;
            l.v755 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g376) = (int128_t)v755;
            // *(int64_t *)(v4 + (int64_t)&g377) = 4;
            l.v756 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g378) = (int128_t)v756;
            // *(int64_t *)(v4 + (int64_t)&g379) = 4;
            l.v757 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g380) = (int128_t)v757;
            // *(int64_t *)(v4 + (int64_t)&g381) = 4;
            // *(int64_t *)(v4 + (int64_t)&g382) = 0;
            // *(int64_t *)(v4 + (int64_t)&g383) = -1;
            // *(int64_t *)(v4 + (int64_t)&g384) = -1;
            // *(int64_t *)(v4 + (int64_t)&g385) = -1;
            // *(int64_t *)(v4 + (int64_t)&g386) = -2;
            // *(int32_t *)(v4 + (int64_t)&g387) = 0;
            // *(int32_t *)(v4 + (int64_t)&g388) = 0;
            // *(int32_t *)(v4 + (int64_t)&g389) = 0;
            // *(int64_t *)(v4 + (int64_t)&g390) = 0;
            l.v758 = 0_i64;
            // *(int64_t *)(v4 + (int64_t)&g393) = v758;
            l.v759 = (0_i64 as i128);
            l.v760 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g392) = (int128_t)v760;
            l.v761 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g391) = (int128_t)v761;
            // *(int64_t *)(v4 + (int64_t)&g394) = 0;
            l.v762 = 0_i64;
            // *v762 = 0;
            // *(int32_t *)(v4 + (int64_t)&g398) = 0;
            // *(char *)(v4 + (int64_t)&g399) = 2;
            // *(int32_t *)(v4 + (int64_t)&g401) = *v382;
            l.v763 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g400), v763);
            // *(int32_t *)(v4 + (int64_t)&g403) = *v385;
            // *(int64_t *)(v4 + (int64_t)&g402) = *v383;
            l.v764 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g404), v764);
            l.v765 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g405), v765);
            l.v766 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g406), v766);
            l.v767 = 0_i64;
            l.v768 = 0_i64;
            // *v768 = (int32_t)v767;
            // *(int32_t *)(v4 + (int64_t)&g408) = 0x3f800000;
            // *(int32_t *)(v4 + (int64_t)&g410) = *v396;
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g409), __asm_movaps(*v395));
            l.v769 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g411), v769);
            // *(int32_t *)(v4 + (int64_t)&g412) = 0;
            l.v770 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g413), v770);
            l.v771 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g414), v771);
            l.v772 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g415) = (int128_t)v772;
            // *(int32_t *)(v4 + (int64_t)&g417) = 0x42480000;
            // *(int32_t *)(v4 + (int64_t)&g432) = *v424;
            l.v773 = (0_i64 as i128);
            l.v774 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g421) = (int128_t)v774;
            l.v775 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g418) = (int128_t)v775;
            // *(int32_t *)(v4 + (int64_t)&g433) = -1;
            l.v776 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g434) = (int128_t)v776;
            // *(int16_t *)(v4 + (int64_t)&g437) = 0;
            // *(int32_t *)(v4 + (int64_t)&g438) = 0x1000001;
            // *(char *)(v4 + (int64_t)&g439) = 1;
            // *(char *)(v4 + (int64_t)&g441) = 0;
            // *(int32_t *)(v4 + (int64_t)&g440) = 0;
            // *(int32_t *)(v4 + (int64_t)&g442) = *v397;
            // *(char *)(v4 + (int64_t)&g443) = *v398;
            // *(char *)(v4 + (int64_t)&g445) = 0;
            // *(int64_t *)(v4 + (int64_t)&g444) = 0;
            // *(char *)(v4 + (int64_t)&g446) = 1;
            // *(int16_t *)(v4 + (int64_t)&g448) = *v431;
            // *(int32_t *)(v4 + (int64_t)&g447) = *v432;
            // *(int16_t *)(v4 + (int64_t)&g449) = 257;
            // *(int32_t *)(v4 + (int64_t)&g450) = 0;
            // *(int16_t *)(v4 + (int64_t)&g451) = 0;
            // *(int64_t *)(v4 + (int64_t)"_status_sizeof") = 0;
            // *(int64_t *)(v4 + (int64_t)"sizeof") = 16;
            // *(int64_t *)(v4 + (int64_t)"nd_pcm_hw_params_get_period_size_min") = 0;
            // *(int64_t *)(v4 + (int64_t)"cxx1112basic_stringIcSt11char_traitsIcESaIcEE7compareEPKc") = 0;
            // *(int64_t *)(v4 + (int64_t)"asic_stringIcSt11char_traitsIcESaIcEE7compareEPKc") = 8;
            // *(int64_t *)(v4 + (int64_t)"aitsIcESaIcEE7compareEPKc") = 4;
            // *(int64_t *)(v4 + (int64_t)&g509) = 4;
            // *(int64_t *)(v4 + (int64_t)"rrorPKc") = 8;
            // *(int64_t *)(v4 + (int64_t)"asic_stringIcSt11char_traitsIcESaIcEE9_M_assignERKS4_") = 8;
            // *(int64_t *)(v4 + (int64_t)"aitsIcESaIcEE9_M_assignERKS4_") = 8;
            // *(int64_t *)(v4 + (int64_t)"RKS4_") = 4;
            // *(int64_t *)(v4 + (int64_t)"NSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEE9_M_appendEPKcm") = 0;
            // *(int32_t *)(v4 + (int64_t)"x1112basic_stringIcSt11char_traitsIcESaIcEE9_M_appendEPKcm") = 0;
            // *(int64_t *)(v4 + (int64_t)"gIcSt11char_traitsIcESaIcEE9_M_appendEPKcm") = 0;
            // *(int64_t *)(v4 + (int64_t)"har_traitsIcESaIcEE9_M_appendEPKcm") = 200;
            // *(int64_t *)(v4 + (int64_t)"cm") = 4;
            // *(int64_t *)(v4 + (int64_t)"Pvm") = 4;
            // *(int64_t *)(v4 + (int64_t)"t7__cxx1112basic_stringIcSt11char_traitsIcESaIcEE7reserveEm") = 0;
            // *(int64_t *)(v4 + (int64_t)"112basic_stringIcSt11char_traitsIcESaIcEE7reserveEm") = 9;
            // *(int64_t *)(v4 + (int64_t)"_stringIcSt11char_traitsIcESaIcEE7reserveEm") = v492;
            // *(int64_t *)(v4 + (int64_t)"cSt11char_traitsIcESaIcEE7reserveEm") = 9;
            // *(int64_t *)(v4 + (int64_t)"r_traitsIcESaIcEE7reserveEm") = 4;
            // *(int64_t *)(v4 + (int64_t)"IcESaIcEE7reserveEm") = v490;
            // *(int64_t *)(v4 + (int64_t)"E7reserveEm") = 4;
            // *(int64_t *)(v4 + (int64_t)"eEm") = 0;
            // *(int64_t *)(v4 + (int64_t)"a_guard_acquire") = 8;
            // *(int64_t *)(v4 + (int64_t)"cxx1112basic_stringIcSt11char_traitsIcESaIcEEC1EOS4_") = 8;
            // *(int64_t *)(v4 + (int64_t)"asic_stringIcSt11char_traitsIcESaIcEEC1EOS4_") = 0;
            l.v777 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)"aitsIcESaIcEEC1EOS4_") = (int128_t)v777;
            l.v778 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)"ingIcSt11char_traitsIcESaIcEEC1EOS4_") = (int128_t)v778;
            // *(int64_t *)(v4 + (int64_t)"OS4_") = *v575;
            l.v779 = 0_i64;
            // *(int64_t *)(v4 + (int64_t)"VN10__cxxabiv120__function_type_infoE") = v779;
            // *(int32_t *)(v4 + (int64_t)"xabiv120__function_type_infoE") = 0x43200000;
            // *(char *)(v4 + (int64_t)"on_type_infoE") = 1;
            // *(int64_t *)(v4 + (int64_t)"w_params_get_period_size_min") = 0;
            // *(int64_t *)(v4 + (int64_t)"_get_period_size_min") = 8;
            // *(int64_t *)(v4 + (int64_t)"iod_size_min") = 0;
            // *(int128_t *)(v4 + (int64_t)"infoE") = (int128_t)__asm_movdqa_93(v636);
            l.v780 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)"row_bad_function_callv") = (int128_t)v780;
            // *(int64_t *)(v4 + (int64_t)"_callv") = *v576;
            // *(int64_t *)(v4 + (int64_t)"ZNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEE10_M_replaceEmmPKcm") = v779;
            l.v781 = 0_i64;
            // *v781 = *v372;
            l.v782 = 0_i64;
            // *v782 = *v585;
            // *(int32_t *)(v4 + (int64_t)"ms_set_tstamp_mode") = 0;
            // *(char *)(v4 + (int64_t)"de") = 0;
            l.v783 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)"s_set_start_threshold") = (int128_t)v783;
            l.v784 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)"snd_pcm_sw_params_set_start_threshold") = (int128_t)v784;
            l.v785 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)"_params_current") = (int128_t)v785;
            // *(int32_t *)(v4 + (int64_t)"shold") = 0;
            l.v786 = (0_i64 as i32);
            // *(int32_t *)(v4 + (int64_t)"d_pcm_hw_params_set_channels") = v786;
            l.v787 = (0_i64 as i32);
            // *(int32_t *)(v4 + (int64_t)"m_hw_params_set_channels") = v787;
            l.v788 = (0_i64 as i32);
            // *(int32_t *)(v4 + (int64_t)"_params_set_channels") = v788;
            // field: Material::grad1 ([f32; 4] @ +144) | *(int32_t *)(v4 + (int64_t)"ams_set_channels") = *(int32_t *)(v4 + 144);
            // *(int64_t *)(v4 + (int64_t)"_min") = 0;
            // *(int64_t *)(v4 + (int64_t)"_pcm_sw_params_set_tstamp_type") = 8;
            l.v789 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)"params_set_tstamp_type") = (int128_t)v789;
            l.v790 = 0_i64;
            // *(int32_t *)(v4 + (int64_t)"set_channels") = (int32_t)v790;
            l.v791 = 0_i64;
            // *(int32_t *)(v4 + (int64_t)"channels") = (int32_t)v791;
            // *(int64_t *)(v4 + (int64_t)"et_tstamp_mode") = 0xffffffff;
            // *(int32_t *)(v4 + (int64_t)"ard_info_free") = 0;
            // *(int32_t *)(v4 + (int64_t)"_free") = 0;
            // *(int64_t *)(v4 + (int64_t)"p_type") = 8;
            // *(int64_t *)(v4 + (int64_t)"nd_ctl_card_info_free") = 0;
            // *(int32_t *)(v4 + (int64_t)"p_mode") = 0;
            // *(int64_t *)(v4 + (int64_t)"xx1112basic_stringIcSt11char_traitsIcESaIcEE10_M_replaceEmmPKcm") = 0;
            l.v792 = 0_i64;
            // *(int64_t *)(v4 + (int64_t)"char_traitsIcESaIcEE10_M_replaceEmmPKcm") = v792;
            // *(int64_t *)(v4 + (int64_t)"IcEE10_M_replaceEmmPKcm") = 4;
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24) | *(int64_t *)(v4 + (int64_t)"_replaceEmmPKcm") = *(int64_t *)(v4 + 24);
            // *(int64_t *)(v4 + (int64_t)"EmmPKcm") = 4;
            // *(int64_t *)(v4 + (int64_t)"_ZNKSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEE4findEcm") = 0;
            // *(int64_t *)(v4 + (int64_t)"_cxx1112basic_stringIcSt11char_traitsIcESaIcEE4findEcm") = 8;
            l.v793 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)"basic_stringIcSt11char_traitsIcESaIcEE4findEcm") = (int128_t)v793;
            // *(int64_t *)(v4 + (int64_t)"11char_traitsIcESaIcEE4findEcm") = 8;
            l.v794 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)"raitsIcESaIcEE4findEcm"), v794);
            // *(int64_t *)(v4 + (int64_t)"indEcm") = 8;
            // *(int64_t *)(v4 + (int64_t)"ZNKSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEE13find_first_ofEPKcmm") = 0;
            // field: Frame::fog_color ([f32; 4] @ +272)
            l.v795 = 0_i64;
            // *(int64_t *)(v4 + (int64_t)"cxx1112basic_stringIcSt11char_traitsIcESaIcEE13find_first_ofEPKcmm") = v795;
            // *(int32_t *)(v4 + (int64_t)"asic_stringIcSt11char_traitsIcESaIcEE13find_first_ofEPKcmm") = 48;
            // *(char *)(v4 + (int64_t)"_stringIcSt11char_traitsIcESaIcEE13find_first_ofEPKcmm") = 1;
            l.v796 = 0_i64;
            // *(int64_t *)(v4 + (int64_t)"ingIcSt11char_traitsIcESaIcEE13find_first_ofEPKcmm") = v796;
            // field: Frame::cam_pos ([f32; 4] @ +256)
            l.v797 = 0_i64;
            // *(int64_t *)(v4 + (int64_t)"1char_traitsIcESaIcEE13find_first_ofEPKcmm") = v797;
            // *(int64_t *)(v4 + (int64_t)"aitsIcESaIcEE13find_first_ofEPKcmm") = 384;
            // *(int32_t *)(v4 + (int64_t)"aIcEE13find_first_ofEPKcmm") = 516;
            l.v798 = 0_i64;
            // *(int64_t *)(v4 + (int64_t)"ind_first_ofEPKcmm") = v798;
            l.v799 = 0_i64;
            // *(int64_t *)(v4 + (int64_t)"_throw") = v799;
            l.v800 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)"t_ofEPKcmm") = (int128_t)v800;
            // field: Material::wave ([f32; 4] @ +112)
            l.v801 = 0_i64;
            // *(int64_t *)(v4 + (int64_t)"ZTVN10__cxxabiv117__class_type_infoE") = v801;
            l.v802 = 0_i64;
            // *(int64_t *)(v4 + (int64_t)"cxxabiv117__class_type_infoE") = v802;
            // *(int64_t *)(v4 + (int64_t)"17__class_type_infoE") = 1;
            // *(int64_t *)(v4 + (int64_t)"s_type_infoE") = v802;
            // *(int64_t *)(v4 + (int64_t)"nfoE") = 0;
            // *(int64_t *)(v4 + (int64_t)"VN10__cxxabiv119__pointer_type_infoE") = 8;
            l.v803 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)"xabiv119__pointer_type_infoE"), v803);
            // *(int64_t *)(v4 + (int64_t)"r_type_infoE") = 8;
            l.v804 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)"nfoE") = (int128_t)v804;
            // *(int64_t *)(v4 + (int64_t)"ow_bad_allocv") = 8;
            // *(int64_t *)(v4 + (int64_t)"llocv") = 0;
            // field: Material::flags ([u32; 4] @ +176)
            l.v805 = 0_i64;
            // *(int64_t *)(v4 + (int64_t)"TVN10__cxxabiv120__si_class_type_infoE") = v805;
            // *(int64_t *)(v4 + (int64_t)"xxabiv120__si_class_type_infoE") = (int64_t)&g2;
            // *(int32_t *)(v4 + (int64_t)"0__si_class_type_infoE") = 6;
            // *(int64_t *)(v4 + (int64_t)"ass_type_infoE") = 0;
            // *(int64_t *)(v4 + (int64_t)"_infoE") = 8;
            l.v806 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)"ZNSt9exceptionD2Ev"), v806);
            // *(int64_t *)(v4 + (int64_t)"Ev") = 8;
            l.v807 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)"_begin_catch") = (int128_t)v807;
            // *(int64_t *)(v4 + (int64_t)"St7__cxx1112basic_stringIcSt11char_traitsIcESaIcEE6resizeEmc") = 4;
            l.v808 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)"1112basic_stringIcSt11char_traitsIcESaIcEE6resizeEmc") = (int128_t)v808;
            // *(int64_t *)(v4 + (int64_t)"IcSt11char_traitsIcESaIcEE6resizeEmc") = 4;
            l.v809 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)"ar_traitsIcESaIcEE6resizeEmc") = (int128_t)v809;
            // *(int64_t *)(v4 + (int64_t)"EE6resizeEmc") = 4;
            l.v810 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)"eEmc"), v810);
            // *(int64_t *)(v4 + (int64_t)"a_pure_virtual") = 4;
            // *(int128_t *)(v4 + (int64_t)"irtual") = (int128_t)__asm_movdqa_93(v605);
            // *(int64_t *)(v4 + (int64_t)"rd_release") = 8;
            l.v811 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)"se"), v811);
            // *(int64_t *)(v4 + (int64_t)"e_exception") = 8;
            // *(int128_t *)(v4 + (int64_t)"ion") = (int128_t)__asm_movdqa_93(v605);
            // *(int64_t *)(v4 + (int64_t)"3_V212steady_clock3nowEv") = 4;
            l.v812 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)"eady_clock3nowEv") = (int128_t)v812;
            // *(int64_t *)(v4 + (int64_t)&g569) = 4;
            l.v813 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)"ersonality_v0") = (int128_t)v813;
            // *(int64_t *)(v4 + (int64_t)"St28__throw_bad_array_new_lengthv") = 4;
            l.v814 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)"row_bad_array_new_lengthv"), v814);
            // *(int64_t *)(v4 + (int64_t)"w_lengthv") = 4;
            l.v815 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g570) = (int128_t)v815;
            // *(int64_t *)(v4 + (int64_t)"2basic_stringIcSt11char_traitsIcESaIcEE14_M_replace_auxEmmmc") = 4;
            // *(int64_t *)(v4 + (int64_t)"tringIcSt11char_traitsIcESaIcEE14_M_replace_auxEmmmc") = 0;
            l.v816 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)"ESaIcEE14_M_replace_auxEmmmc") = (int128_t)v816;
            l.v817 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)"t11char_traitsIcESaIcEE14_M_replace_auxEmmmc") = (int128_t)v817;
            // *(int64_t *)(v4 + (int64_t)"ace_auxEmmmc") = *(int64_t *)(v4 + 120);
            // field: SceneSlot::generations (Vec<u32> @ +48)
            l.v818 = 0_i64;
            // *(int64_t *)(v4 + (int64_t)"mmmc") = v818;
            l.v819 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)"rime_rehash_policy14_M_need_rehashEmmm") = (int128_t)v819;
            l.v820 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)"KSt8__detail20_Prime_rehash_policy14_M_need_rehashEmmm") = (int128_t)v820;
            // *(int64_t *)(v4 + (int64_t)"cy14_M_need_rehashEmmm") = *v467;
            // *(int64_t *)(v4 + (int64_t)"eed_rehashEmmm") = v818;
            // *(int64_t *)(v4 + (int64_t)"shEmmm") = *(int64_t *)(v4 + 200);
            // field: SceneNode::dirty_flags (u8 @ +320)
            l.v821 = 0_i64;
            // *(int64_t *)(v4 + (int64_t)"ZNKSt8__detail20_Prime_rehash_policy11_M_next_bktEm") = v821;
            // *(int64_t *)(v4 + (int64_t)"detail20_Prime_rehash_policy11_M_next_bktEm") = (int64_t)&g1;
            // *(int32_t *)(v4 + (int64_t)"_Prime_rehash_policy11_M_next_bktEm") = 136;
            // *(int64_t *)(v4 + (int64_t)"ehash_policy11_M_next_bktEm") = (int64_t)&g424;
            // *(int64_t *)(v4 + (int64_t)"licy11_M_next_bktEm") = 12;
            // *(int64_t *)(v4 + (int64_t)"_next_bktEm") = (int64_t)&g1;
            // *(int32_t *)(v4 + (int64_t)"tEm") = 136;
            // field: Material::cp (Vec<vec4<f32> @ +192)
            l.v822 = 0_i64;
            // *(int64_t *)(v4 + (int64_t)"St7__cxx1112basic_stringIcSt11char_traitsIcESaIcEE7compareEmmPKc") = v822;
            // field: Frame::ambient ([f32; 4] @ +304)
            l.v823 = 0_i64;
            // *(int64_t *)(v4 + (int64_t)"1112basic_stringIcSt11char_traitsIcESaIcEE7compareEmmPKc") = v823;
            // *(int64_t *)(v4 + (int64_t)"c_stringIcSt11char_traitsIcESaIcEE7compareEmmPKc") = (int64_t)&g1;
            // *(int32_t *)(v4 + (int64_t)"IcSt11char_traitsIcESaIcEE7compareEmmPKc") = 136;
            // *(int64_t *)(v4 + (int64_t)"ar_traitsIcESaIcEE7compareEmmPKc") = (int64_t)&g425;
            // *(int64_t *)(v4 + (int64_t)"sIcESaIcEE7compareEmmPKc") = 12;
            // *(int64_t *)(v4 + (int64_t)"EE7compareEmmPKc") = (int64_t)&g1;
            // *(int32_t *)(v4 + (int64_t)"reEmmPKc") = 136;
            // *(int64_t *)(v4 + (int64_t)&g571) = *(int64_t *)(v4 + 184);
            // field: Frame::fog ([f32; 4] @ +288)
            l.v824 = 0_i64;
            // *(int64_t *)(v4 + (int64_t)"ZNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEE9_M_createERmm") = v824;
            // *(int64_t *)(v4 + (int64_t)"xx1112basic_stringIcSt11char_traitsIcESaIcEE9_M_createERmm") = (int64_t)&g1;
            // *(int32_t *)(v4 + (int64_t)"sic_stringIcSt11char_traitsIcESaIcEE9_M_createERmm") = 136;
            // *(int64_t *)(v4 + (int64_t)"ngIcSt11char_traitsIcESaIcEE9_M_createERmm") = (int64_t)&g426;
            // *(int64_t *)(v4 + (int64_t)"char_traitsIcESaIcEE9_M_createERmm") = 12;
            // *(int64_t *)(v4 + (int64_t)"itsIcESaIcEE9_M_createERmm") = (int64_t)&g1;
            // *(int32_t *)(v4 + (int64_t)"IcEE9_M_createERmm") = 136;
            // *(int64_t *)(v4 + (int64_t)"createERmm") = *(int64_t *)(v4 + 840);
            // *(int64_t *)(v4 + (int64_t)"mm") = *(int64_t *)(v4 + 280);
            // *(int64_t *)(v4 + (int64_t)"_rethrow") = (int64_t)&g2;
            // *(int32_t *)(v4 + (int64_t)&g572) = 152;
            // *(int64_t *)(v4 + (int64_t)"_throw_out_of_range_fmtPKcz") = (int64_t)&g427;
            // *(int64_t *)(v4 + (int64_t)"ut_of_range_fmtPKcz") = 11;
            // *(int64_t *)(v4 + (int64_t)"nge_fmtPKcz") = (int64_t)&g2;
            // *(int32_t *)(v4 + (int64_t)"Kcz") = 152;
            l.v825 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)"t7__cxx1112basic_stringIcSt11char_traitsIcESaIcEE9_M_mutateEmmPKcm") = (int128_t)v825;
            l.v826 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)"_stringIcSt11char_traitsIcESaIcEE9_M_mutateEmmPKcm") = (int128_t)v826;
            l.v827 = 0_i64;
            // *(int64_t *)(v4 + (int64_t)"r_traitsIcESaIcEE9_M_mutateEmmPKcm") = v827;
            l.v828 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)"IcESaIcEE9_M_mutateEmmPKcm"), v828);
            // unsigned char v829 = *(char *)(v4 + 15);
            l.v830 = 0_i64;
            // *(char *)(v4 + (int64_t)"ateEmmPKcm") = v829;
            l.v831 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)"_Hash_bytesPKvmm"), v831);
            l.v832 = 0_i64;
            // *(int64_t *)(v4 + (int64_t)&g573) = v832;
            l.v833 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)"teEmmPKcm"), v833);
            // field: Material::specular ([f32; 4] @ +64)
            l.v834 = 0_i64;
            // *(int64_t *)(v4 + (int64_t)"__cxx1112basic_stringIcSt11char_traitsIcESaIcEE8_M_eraseEmm") = v834;
            l.v835 = 0_i64;
            // *(int64_t *)(v4 + (int64_t)"2basic_stringIcSt11char_traitsIcESaIcEE8_M_eraseEmm") = v835;
            l.v836 = (0_i64 as i128);
            l.v837 = (0_i64 as i128);
            l.v838 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)"tringIcSt11char_traitsIcESaIcEE8_M_eraseEmm") = (int128_t)v838;
            l.v839 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)"traitsIcESaIcEE8_M_eraseEmm") = (int128_t)v839;
            l.v840 = (0_i64 as i32);
            // *(int32_t *)(v4 + (int64_t)"_M_eraseEmm") = v840;
            l.v841 = (0_i64 as i32);
            // *(int32_t *)(v4 + (int64_t)"St11char_traitsIcESaIcEENSt7__cxx1112basic_stringIT_T0_T1_EEPKS5_RKS8_") = v841;
            l.v842 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)"raseEmm"), v842);
            l.v843 = 0_i64;
            // *(int64_t *)(v4 + (int64_t)"char_traitsIcESaIcEENSt7__cxx1112basic_stringIT_T0_T1_EEPKS5_RKS8_") = v843;
            // field: Frame::sun_color ([f32; 4] @ +336)
            l.v844 = 0_i64;
            // *(int64_t *)(v4 + (int64_t)"itsIcESaIcEENSt7__cxx1112basic_stringIT_T0_T1_EEPKS5_RKS8_") = v844;
            // *(int64_t *)(v4 + (int64_t)"IcEENSt7__cxx1112basic_stringIT_T0_T1_EEPKS5_RKS8_") = (int64_t)&g600;
            // *(int32_t *)(v4 + (int64_t)"__cxx1112basic_stringIT_T0_T1_EEPKS5_RKS8_") = 136;
            // *(int64_t *)(v4 + (int64_t)"2basic_stringIT_T0_T1_EEPKS5_RKS8_") = (int64_t)&g423;
            // *(int64_t *)(v4 + (int64_t)"tringIT_T0_T1_EEPKS5_RKS8_") = 15;
            // *(int64_t *)(v4 + (int64_t)"T0_T1_EEPKS5_RKS8_") = (int64_t)&g600;
            // *(int32_t *)(v4 + (int64_t)"PKS5_RKS8_") = 136;
            // *(int64_t *)(v4 + (int64_t)"8_") = *(int64_t *)(v4 + 104);
            // *(int64_t *)(v4 + (int64_t)"_end_catch") = *(int64_t *)(v4 + 328);
            // *(int64_t *)(v4 + (int64_t)"ch") = (int64_t)&g600;
            // *(int32_t *)(v4 + (int64_t)"9__throw_logic_errorPKc") = 136;
            // *(int64_t *)(v4 + (int64_t)"_logic_errorPKc") = (int64_t)"kr-joint-storagemesh.arena_allocnormalize(f.pwd)kr-reflect-depth";
            // *(int64_t *)(v4 + (int64_t)"rrorPKc") = 16;
            // *(int64_t *)(v4 + (int64_t)"__cxa_free_exception") = (int64_t)&g600;
            // *(int32_t *)(v4 + (int64_t)"ee_exception") = 136;
            // *(int128_t *)(v4 + (int64_t)"tion") = (int128_t)__asm_movdqu_98(v605);
            // field: CFrag::mpos ([f32; 3] @ +240) | *(int64_t *)(v4 + (int64_t)"els_min") = *(int64_t *)(v4 + 240);
            // field: CFrag::vcolor ([f32; 4] @ +224)
            l.v845 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)"params_get_channels_min"), v845);
            l.v846 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)"snd_pcm_avail_delay") = (int128_t)v846;
            l.v847 = 0_i64;
            // *(int64_t *)(v4 + (int64_t)"cm_hw_params_malloc") = v847;
            l.v848 = (0_i64 as i128);
            l.v849 = (0_i64 as i128);
            l.v850 = (0_i64 as i128);
            l.v851 = (0_i64 as i128);
            // *(int128_t *)(v4 + (int64_t)"lay") = (int128_t)__asm_movaps_92(v848);
            // *(int128_t *)(v4 + (int64_t)"arams_any") = (int128_t)__asm_movaps_92(v849);
            l.v852 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)"l_card_info_malloc") = (int128_t)v852;
            // *(int128_t *)(v4 + (int64_t)"oc") = (int128_t)__asm_movaps_92(v851);
            l.v853 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)"_to_frames") = (int128_t)v853;
            l.v854 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)"rams_malloc"), v854);
            // *(char *)(v4 + (int64_t)"pcm_hw_params_set_access") = v829;
            l.v855 = (0_i64 as i8);
            // *(char *)(v4 + (int64_t)"cm_hw_params_set_access") = v855;
            // *(char *)(v4 + (int64_t)"m_hw_params_set_access") = 1;
            // *(char *)(v4 + (int64_t)"_hw_params_set_access") = v829;
            // *(int16_t *)(v4 + (int64_t)"hw_params_set_access") = 0;
            l.v856 = 0_i64;
            l.v857 = 0_i64;
            // *(int128_t *)v857 = (int128_t)v856;
            l.v858 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g804) = (int128_t)v858;
            l.v859 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g802) = (int128_t)v859;
            l.v860 = 0_i64;
            l.v861 = (0_i64 as i128);
            l.v862 = 0_i64;
            l.v863 = (0_i64 as i128);
            l.v864 = 0_i64;
            l.v865 = (0_i64 as i128);
            l.v866 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)"M\v") = (int128_t)v866;
            l.v867 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g798) = (int128_t)v867;
            l.v868 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g796) = (int128_t)v868;
            l.v869 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g792) = (int128_t)v869;
            // *(int64_t *)(v4 + (int64_t)&g805) = *v468;
            // *(int64_t *)(v4 + (int64_t)&g806) = v779;
            l.v870 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g808) = (int128_t)v870;
            l.v871 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g807) = (int128_t)v871;
            // *(int64_t *)(v4 + (int64_t)&g809) = *v588;
            // *(int64_t *)(v4 + (int64_t)&g810) = v779;
            l.v872 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g812) = (int128_t)v872;
            l.v873 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g811) = (int128_t)v873;
            // *(int64_t *)(v4 + (int64_t)&g813) = *v589;
            // *(int64_t *)(v4 + (int64_t)&g814) = v779;
            // *(int64_t *)(v4 + (int64_t)&g817) = 1;
            // *(int64_t *)(v4 + (int64_t)&g818) = 0;
            // *(int32_t *)(v4 + (int64_t)&g819) = -2;
            // *(int64_t *)(v4 + (int64_t)&g820) = 0;
            // *(char *)(v4 + (int64_t)&g830) = 0;
            // *(int64_t *)(v4 + (int64_t)&g829) = 0;
            // *(char *)(v4 + (int64_t)&g581) = 3;
            // *(char *)(v4 + (int64_t)&g580) = 0;
            l.mem12 = vec![0u8; (16_i64 as usize).min(65536)];
            l.v246 = l.v830;
            l.v247 = l.v492;
            l.v248 = l.v572;
            l.v249 = l.v571;
            l.v250 = 0_i64;
            l.v251 = l.v574;
            l.v252 = l.v363;
            return Some(if l.mem12.is_empty() { 477 } else { 479 });
        }
        477 => {
            return Some(419);
        }
        478 => {
            return Some(501);
        }
        479 => {
            l.v876 = (l.mem12.len() as i64);
            // *(int64_t *)(v4 + (int64_t)&g624) = 0x200000002;
            // *(int64_t *)v860 = 16;
            // *(int64_t *)(v4 + (int64_t)&g621) = v876;
            // *(char *)v864 = 0;
            l.v883 = (0_i64 as i128);
            // __asm_movups_94(*(int128_t *)mem12, v883);
            // *(int64_t *)v862 = 16;
            l.mem13 = vec![0u8; (7_i64 as usize).min(65536)];
            l.v253 = l.v830;
            l.v254 = l.v876;
            l.v255 = l.v572;
            l.v256 = l.v571;
            l.v257 = 0_i64;
            l.v258 = l.v574;
            l.v259 = l.v363;
            return Some(if l.mem13.is_empty() { 480 } else { 482 });
        }
        _ => None,
    }
}

// split-helper 13/14 | addr=0xcc9c80 | source=crates/kr-render/src/krunker.rs:207 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cc9c80_part12(l: &mut LocalsCC9C80, pc: usize) -> Option<usize> {
    match pc {
        480 => {
            return Some(434);
        }
        481 => {
            return Some(500);
        }
        482 => {
            l.v884 = (l.mem13.len() as i64);
            // *(int32_t *)(v884 + 3) = 0x676e6973;
            // *(int32_t *)mem13 = 0x7373696d;
            // *(int32_t *)(v4 + (int64_t)"o_free") = -1;
            // *(int32_t *)(v4 + (int64_t)"er_size_max") = -1;
            // *(int64_t *)(v4 + (int64_t)"ice_name_free_hint") = 0;
            // *v371 = 7;
            l.v877 = l.v384;
            // *v877 = v884;
            l.v878 = 0_i64;
            l.v879 = l.v878;
            // *v879 = 7;
            // *(int16_t *)(v4 + (int64_t)"_free_hint") = 1;
            // __asm_movups_94(*(int128_t *)(v4 + (int64_t)"te_min"), __asm_xorps(v883, v883));
            // *(char *)(v4 + (int64_t)"ree_hint") = 0;
            l.v880 = 0_i64;
            l.v881 = (0_i64 as u64);
            l.v882 = 0_i64;
            l.v885 = l.v830;
            return Some(if (0_i64 != 0_i64) { 483 } else { 484 });
        }
        483 => {
            l.v886 = (0_i64 as u32);
            // function_c07350(v4 + (int64_t)&g458, v881, v882, v886);
            l.v885 = (l.v886 as i64);
            return Some(484);
        }
        484 => {
            return Some(if (0_i64 > (l.v881 as i64)) { 485 } else { 497 });
        }
        485 => {
            l.v887 = 0_i64;
            l.v888 = (l.v779 as i32);
            l.v874 = ((l.v888 as i64) as i32);
            l.v875 = 0_i64;
            return Some(if (0_i64 != (l.v888 as i64)) { 486 } else { 488 });
        }
        486 => {
            return Some(506);
        }
        487 => {
            return Some(496);
        }
        488 => {
            l.v889 = (0_i64 as u64);
            l.v282 = l.v885;
            l.v283 = l.v876;
            l.v284 = (l.v889 as i64);
            l.v285 = (l.v881 as i64);
            l.v286 = l.v572;
            l.v287 = l.v571;
            l.v288 = 0_i64;
            l.v289 = l.v882;
            l.v290 = l.v363;
            return Some(if ((l.v889 as i64) > (l.v881 as i64)) { 489 } else { 493 });
        }
        489 => {
            // field: CFrag::vcolor ([f32; 4] @ +224)
            l.v890 = 0_i64;
            l.v874 = ((l.v888 as i64) as i32);
            l.v875 = 0_i64;
            return Some(if (0_i64 != -1_i64) { 490 } else { 491 });
        }
        490 => {
            l.v874 = ((l.v888 as i64) as i32);
            l.v875 = 0_i64;
            return Some(491);
        }
        491 => {
            return Some(506);
        }
        492 => {
            return Some(495);
        }
        493 => {
            return Some(343);
        }
        494 => {
            return Some(495);
        }
        495 => {
            return Some(496);
        }
        496 => {
            return Some(499);
        }
        497 => {
            l.v874 = (l.v779 as i32);
            l.v875 = 0_i64;
            return Some(506);
        }
        498 => {
            return Some(499);
        }
        499 => {
            return Some(500);
        }
        500 => {
            return Some(501);
        }
        501 => {
            return Some(502);
        }
        502 => {
            l.v891 = 0_i64;
            l.v893 = l.v894;
            // *v893 = (int32_t)v891;
            // function_1b03e60(v895);
            l.v896 = (0_i64 as i128);
            l.v897 = l.v898;
            l.v899 = l.v900;
            l.v901 = l.v902;
            return Some(504);
        }
        503 => {
            return Some(504);
        }
        504 => {
            l.v903 = ((l.v896 as i64) as i128);
            l.v904 = (0_i64 as i128);
            l.v905 = (0_i64 as i128);
            l.v906 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g620) = (int128_t)v906;
            l.v907 = 0_i64;
            // *(int128_t *)(v4 + (int64_t)&g642) = (int128_t)v907;
            // *(int128_t *)(v4 + (int64_t)"lose") = (int128_t)__asm_movaps_92(v905);
            // *(int64_t *)(v4 + (int64_t)"o_set_stream") = 0;
            l.v83 = ((l.v905 as i64) as i128);
            l.v81 = ((l.v904 as i64) as i128);
            l.v36 = l.v897;
            l.v37 = (l.v908 as i64);
            l.v35 = l.v899;
            l.v32 = l.v909;
            l.v31 = l.v910;
            l.v21 = l.v901;
            l.v77 = l.v911;
            l.v40 = 0_i64;
            return Some(26);
        }
        505 => {
            return Some(506);
        }
        506 => {
            l.v912 = l.v875;
            // function_c05020(v601, v596, v881, v882, v860, v912);
            // *v762 = 1;
            // *(int32_t *)(v4 + (int64_t)&g396) = (int32_t)v880;
            // *(int32_t *)(v4 + (int64_t)&g397) = v874;
            l.mem14 = vec![0u8; (14_i64 as usize).min(65536)];
            l.v260 = l.v882;
            l.v261 = l.v876;
            l.v262 = l.v860;
            l.v263 = l.v912;
            l.v264 = 0_i64;
            l.v265 = l.v882;
            l.v266 = l.v363;
            return Some(if l.mem14.is_empty() { 507 } else { 509 });
        }
        507 => {
            return Some(440);
        }
        508 => {
            return Some(530);
        }
        509 => {
            l.v913 = (l.mem14.len() as i64);
            // *(int64_t *)(v913 + 6) = 0x305f65706f63732f;
            // *mem14 = 0x732f7365706f6373;
            // *(int64_t *)v381 = 14;
            l.v914 = 0_i64;
            // *(int64_t *)v914 = v913;
            // *(int64_t *)(v4 + (int64_t)"ream") = 14;
            l.v915 = 0_i64;
            // *(char *)v915 = 0;
            // *v380 = -0x8000000000000000;
            l.v916 = 0_i64;
            // *v628 = 1;
            // *(int32_t *)(v4 + (int64_t)&g11) = (int32_t)v916;
            // *(int32_t *)(v4 + (int64_t)&g12) = 1;
            return Some(if (0_i64 != -1_i64) { 510 } else { 511 });
        }
        510 => {
            // function_c06a30(v626);
            return Some(511);
        }
        511 => {
            l.v917 = 0_i64;
            // field: SceneSlot::generations (Vec<u32> @ +48) | *(int64_t *)(v4 + (int64_t)&g9 + 48) = v917;
            l.v918 = (0_i64 as i128);
            l.v919 = (0_i64 as i128);
            l.v920 = (0_i64 as i128);
            // field: Material::uv0 ([f32; 4] @ +32) | __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g9 + 32), v920);
            // field: Material::emissive ([f32; 4] @ +16) | __asm_movups_94(*(int128_t *)(v4 + (int64_t)&g9 + 16), v919);
            // __asm_movups_94(*(int128_t *)v626, v918);
            l.mem15 = vec![0u8; (18_i64 as usize).min(65536)];
            l.v267 = 0_i64;
            l.v268 = l.v876;
            l.v269 = l.v860;
            l.v270 = l.v912;
            l.v271 = 0_i64;
            l.v272 = l.v626;
            l.v273 = l.v363;
            return Some(if l.mem15.is_empty() { 512 } else { 514 });
        }
        512 => {
            return Some(452);
        }
        513 => {
            return Some(529);
        }
        514 => {
            l.v921 = (l.mem15.len() as i64);
            // __asm_movups_94(*(int128_t *)mem15, __asm_movups(0x656c63697465722f73656c6369746572));
            // field: Material::emissive ([f32; 4] @ +16) | *(int16_t *)(v921 + 16) = (int16_t)"errorPKc";
            // *v877 = 18;
            // *v879 = v921;
            // *(int64_t *)(v4 + (int64_t)"_format") = 18;
            l.v922 = 0_i64;
            // *(char *)v922 = 0;
            // *v371 = -0x8000000000000000;
            l.v923 = 0_i64;
            // *v632 = 1;
            // *(int32_t *)(v4 + (int64_t)&g20) = (int32_t)v923;
            // *(int32_t *)(v4 + (int64_t)&g21) = 1;
            return Some(if (0_i64 != -1_i64) { 515 } else { 516 });
        }
        515 => {
            // function_c06a30(v630);
            return Some(516);
        }
        516 => {
            l.v924 = 0_i64;
            // field: SceneSlot::generations (Vec<u32> @ +48) | *(int64_t *)(v4 + (int64_t)&g18 + 48) = v924;
            l.v925 = (0_i64 as i128);
            l.v926 = (0_i64 as i128);
            l.v927 = 0_i64;
            // field: Material::uv0 ([f32; 4] @ +32) | *(int128_t *)(v4 + (int64_t)&g18 + 32) = (int128_t)v927;
            l.v928 = 0_i64;
            // field: Material::emissive ([f32; 4] @ +16) | *(int128_t *)(v4 + (int64_t)&g18 + 16) = (int128_t)v928;
            // *(int128_t *)v630 = (int128_t)__asm_movdqu_98(v925);
            l.v929 = (0_i64 as u32);
            // function_c492c0(*v705, *(int64_t *)v707, *v781, v929);
            // *v768 = (int32_t)__asm_movd_106(v925);
            l.mem12.clear();
            // function_b70a60(v370, "kr_render_profilefeatherglow_0star_0", 17);
            l.v930 = 0_i64;
            return Some(if (l.v930 == -1_i64) { 517 } else { 519 });
        }
        517 => {
            return Some(442);
        }
        518 => {
            return Some(528);
        }
        519 => {
            l.v931 = 0_i64;
            l.v932 = 0_i64;
            l.mem16 = vec![0u8; (17_i64 as usize).min(65536)];
            l.v296 = (l.v929 as i64);
            l.v297 = l.v931;
            l.v298 = l.v930;
            l.v299 = l.v630;
            l.v300 = 17_i64;
            return Some(if l.mem16.is_empty() { 520 } else { 522 });
        }
        _ => None,
    }
}

// split-helper 14/14 | addr=0xcc9c80 | source=crates/kr-render/src/krunker.rs:207 | blocks=520..531
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cc9c80_part13(l: &mut LocalsCC9C80, pc: usize) -> Option<usize> {
    match pc {
        520 => {
            return Some(413);
        }
        521 => {
            return Some(527);
        }
        522 => {
            l.v933 = (l.mem16.len() as i64);
            l.v934 = (0_i64 as i128);
            l.v935 = (0_i64 as i128);
            l.v936 = (0_i64 as i128);
            l.v937 = 0_i64;
            l.v938 = (0_i64 as i128);
            l.v939 = (0_i64 as i128);
            l.v940 = (0_i64 as i128);
            // __asm_movq(*(int64_t *)(v937 + v933), v940);
            // v937 += 8;
            l.v308 = l.v932;
            l.v309 = 16_i64;
            l.v310 = l.v931;
            l.v311 = l.v930;
            l.v312 = l.v933;
            l.v313 = 17_i64;
            return Some(523);
        }
        523 => {
            return Some(if (l.v937 != 16_i64) { 524 } else { 525 });
        }
        524 => {
            l.v938 = (0_i64 as i128);
            l.v939 = (0_i64 as i128);
            l.v940 = (0_i64 as i128);
            // __asm_movq(*(int64_t *)(v937 + v933), v940);
            // v937 += 8;
            l.v308 = l.v932;
            l.v309 = 16_i64;
            l.v310 = l.v931;
            l.v311 = l.v930;
            l.v312 = l.v933;
            l.v313 = 17_i64;
            return Some(523);
        }
        525 => {
            return Some(421);
        }
        526 => {
            return Some(527);
        }
        527 => {
            return Some(528);
        }
        528 => {
            return Some(529);
        }
        529 => {
            return Some(530);
        }
        530 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0xcc9c80 | size=22366B | source=crates/kr-render/src/krunker.rs:207
// attributed_module=kr_render::renderer | attr_crate=kr-render | attr_source=crates/kr-render/src/renderer.rs:207 | confidence=low (uncertain)
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_cc9c80(a1: i64, a2: i64, a3: i64, a4: i64, a5: i64, a6: i64) -> i64 {
    let mut l = LocalsCC9C80 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        dest_mem: 0_i64,
        mem: Vec::new(),
        mem10: Vec::new(),
        mem11: Vec::new(),
        mem12: Vec::new(),
        mem13: Vec::new(),
        mem14: Vec::new(),
        mem15: Vec::new(),
        mem16: Vec::new(),
        mem17: Vec::new(),
        mem18: Vec::new(),
        mem19: Vec::new(),
        mem2: Vec::new(),
        mem20: Vec::new(),
        mem21: Vec::new(),
        mem22: Vec::new(),
        mem23: Vec::new(),
        mem24: Vec::new(),
        mem25: Vec::new(),
        mem26: Vec::new(),
        mem27: Vec::new(),
        mem28: 0_i64,
        mem29: Vec::new(),
        mem3: Vec::new(),
        mem30: Vec::new(),
        mem31: Vec::new(),
        mem32: Vec::new(),
        mem33: Vec::new(),
        mem34: Vec::new(),
        mem35: Vec::new(),
        mem36: Vec::new(),
        mem37: Vec::new(),
        mem38: Vec::new(),
        mem39: Vec::new(),
        mem4: Vec::new(),
        mem40: Vec::new(),
        mem41: Vec::new(),
        mem42: Vec::new(),
        mem43: Vec::new(),
        mem44: Vec::new(),
        mem45: Vec::new(),
        mem46: Vec::new(),
        mem47: Vec::new(),
        mem48: Vec::new(),
        mem49: Vec::new(),
        mem5: Vec::new(),
        mem50: Vec::new(),
        mem51: Vec::new(),
        mem52: Vec::new(),
        mem6: Vec::new(),
        mem7: Vec::new(),
        mem8: Vec::new(),
        mem9: Vec::new(),
        v1: 0_i128,
        v10: 0_i64,
        v100: 0_i64,
        v1000: 0_i64,
        v1001: 0_i64,
        v1002: 0_i64,
        v1003: 0_i64,
        v1004: 0_i128,
        v1005: 0_i64,
        v1006: 0_i64,
        v1007: 0_i64,
        v1008: 0_i64,
        v101: 0_i64,
        v1010: 0_i128,
        v1011: 0_i64,
        v1012: 0_i128,
        v1013: 0_i128,
        v1014: 0_i64,
        v1015: 0_i64,
        v1016: 0_i128,
        v1017: 0_i128,
        v1018: 0_i128,
        v1019: 0_i128,
        v102: 0_i64,
        v1020: 0_i64,
        v1021: 0_i64,
        v1022: 0_i64,
        v1023: 0_i64,
        v1024: 0_i64,
        v1025: 0_i64,
        v1026: 0_i64,
        v1027: 0_i64,
        v1028: 0_i64,
        v1029: 0_i64,
        v103: 0_i64,
        v1030: 0_i64,
        v1031: 0_i64,
        v1032: 0_i64,
        v1033: 0_i64,
        v1034: 0_i64,
        v1035: 0_i128,
        v1036: 0_i128,
        v1037: 0_i64,
        v1038: 0_i128,
        v1039: 0_i128,
        v104: 0_i64,
        v1040: 0_i64,
        v1041: 0_i64,
        v1042: 0_i64,
        v1043: 0_i64,
        v1044: 0_i64,
        v1045: 0_i64,
        v1046: 0_i64,
        v1047: 0_i64,
        v1048: 0_i64,
        v1049: 0_i64,
        v105: 0_i64,
        v1050: 0_i64,
        v1051: 0_i64,
        v1052: 0_i64,
        v1053: 0_u32,
        v1054: 0_i64,
        v1055: 0_i64,
        v1056: 0_i8,
        v1057: 0_i64,
        v1058: 0_i128,
        v1059: 0_i128,
        v106: 0_i64,
        v1060: 0_i64,
        v1061: 0_i64,
        v1062: 0_i64,
        v1063: 0_i64,
        v1064: 0_i64,
        v1065: 0_i64,
        v1066: 0_i64,
        v1067: 0_u32,
        v1068: 0_i64,
        v1069: 0_i8,
        v107: 0_i64,
        v1070: 0_i64,
        v1071: 0_i128,
        v1072: 0_i128,
        v1073: 0_i64,
        v1074: 0_i64,
        v1075: 0_i64,
        v1076: 0_i64,
        v1077: 0_i64,
        v1078: 0_i64,
        v1079: 0_i64,
        v108: 0_i64,
        v1080: 0_i64,
        v1081: 0_i64,
        v1082: 0_i64,
        v1083: 0_i64,
        v1084: 0_i128,
        v1085: 0_i128,
        v1086: 0_i64,
        v1087: 0_i64,
        v1088: 0_i64,
        v1089: 0_i64,
        v109: 0_i64,
        v1090: 0_i64,
        v1091: 0_i64,
        v1092: 0_i64,
        v1093: 0_i8,
        v1094: 0_i64,
        v1095: 0_i64,
        v1096: 0_i64,
        v1098: 0_i64,
        v1099: 0_i64,
        v11: 0_i64,
        v110: 0_i64,
        v1100: 0_i64,
        v1101: 0_i64,
        v1102: 0_i64,
        v1103: 0_i64,
        v1104: 0_i64,
        v1105: 0_i64,
        v1106: 0_i64,
        v1107: 0_i64,
        v1108: 0_i64,
        v1109: 0_i64,
        v111: 0_i64,
        v1110: 0_i8,
        v1111: 0_i64,
        v1112: 0_i64,
        v1113: 0_i64,
        v1114: 0_i64,
        v1115: 0_i128,
        v1116: 0_i128,
        v1117: 0_i64,
        v1118: 0_i128,
        v1119: 0_i128,
        v112: 0_i128,
        v1120: 0_i128,
        v1121: 0_i128,
        v1122: 0_i64,
        v1123: 0_i128,
        v1124: 0_i64,
        v1125: 0_i64,
        v1126: 0_i64,
        v1127: 0_i64,
        v1128: 0_i64,
        v1129: 0_i64,
        v113: 0_i64,
        v1130: 0_i64,
        v1131: 0_i64,
        v1132: 0_i64,
        v1133: 0_i64,
        v1134: 0_i64,
        v1135: 0_i64,
        v1136: 0_i64,
        v1137: 0_i64,
        v1138: 0_i64,
        v1139: 0_i64,
        v114: 0_i64,
        v1140: 0_i128,
        v1141: 0_i128,
        v1142: 0_i64,
        v1143: 0_i64,
        v1144: 0_i64,
        v1145: 0_i64,
        v1146: 0_i64,
        v1147: 0_i64,
        v1148: 0_i64,
        v1149: 0_i64,
        v115: 0_i64,
        v1150: 0_i64,
        v1151: 0_i64,
        v1152: 0_i64,
        v1153: 0_i128,
        v1154: 0_i128,
        v1155: 0_i128,
        v1156: 0_i32,
        v1157: 0_i64,
        v1158: 0_i64,
        v1159: 0_i64,
        v116: 0_i8,
        v1160: 0_i64,
        v1161: 0_i64,
        v1162: 0_i64,
        v1163: 0_i64,
        v1164: 0_i64,
        v1165: 0_i128,
        v1166: 0_i64,
        v1167: 0_i128,
        v1168: 0_i64,
        v1169: 0_i128,
        v117: 0_i64,
        v1170: 0_i64,
        v1171: 0_i128,
        v1172: 0_i64,
        v1173: 0_i64,
        v1174: 0_i128,
        v1175: 0_i64,
        v1176: 0_i64,
        v1177: 0_i64,
        v1178: 0_i64,
        v1179: 0_i64,
        v118: 0_i64,
        v1180: 0_i64,
        v1181: 0_i64,
        v1182: 0_i64,
        v1183: 0_i64,
        v1184: 0_i128,
        v1185: 0_i64,
        v1186: 0_i64,
        v1187: 0_i64,
        v1188: 0_i64,
        v1189: 0_i128,
        v119: 0_i64,
        v1190: 0_i128,
        v1191: 0_i64,
        v1192: 0_i64,
        v1193: 0_i64,
        v1194: 0_i64,
        v1195: 0_i64,
        v1196: 0_i64,
        v1197: 0_i64,
        v1198: 0_i64,
        v1199: 0_i64,
        v12: 0_i64,
        v120: 0_i64,
        v1200: 0_u64,
        v1201: 0_i64,
        v1202: 0_i64,
        v1203: 0_i64,
        v1204: 0_i64,
        v1205: 0_i64,
        v1206: 0_i64,
        v1207: 0_i64,
        v1208: 0_i64,
        v1209: 0_i64,
        v121: 0_i128,
        v1210: 0_u64,
        v1211: 0_i64,
        v1212: 0_i64,
        v1213: 0_i64,
        v1214: 0_i64,
        v1215: 0_i64,
        v1216: 0_i64,
        v1217: 0_i64,
        v1218: 0_i64,
        v1219: 0_i64,
        v122: 0_i128,
        v1220: 0_i64,
        v1221: 0_i8,
        v1222: 0_i64,
        v1223: 0_i64,
        v1224: 0_i64,
        v1225: 0_i64,
        v1226: 0_i64,
        v1227: 0_i64,
        v1228: 0_i64,
        v1229: 0_u32,
        v123: 0_i64,
        v1230: 0_i64,
        v1231: 0_i64,
        v1232: 0_i64,
        v1233: 0_i8,
        v1234: 0_i64,
        v1235: 0_i64,
        v1236: 0_i32,
        v1237: 0_i64,
        v1238: 0_i64,
        v1239: 0_i64,
        v124: 0_i64,
        v1240: 0_i8,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i128,
        v132: 0_i64,
        v133: 0_i128,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_i64,
        v137: 0_i64,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_i128,
        v141: 0_i64,
        v142: 0_i128,
        v143: 0_i64,
        v144: 0_i128,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i128,
        v148: 0_i128,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_i128,
        v151: 0_i64,
        v152: 0_i64,
        v153: 0_i64,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_i64,
        v157: 0_i128,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_i64,
        v160: 0_i64,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0_i128,
        v165: 0_i64,
        v166: 0_i64,
        v167: 0_i64,
        v168: 0_i64,
        v169: 0_i64,
        v17: 0_i64,
        v170: 0_i64,
        v171: 0_i32,
        v172: 0_i64,
        v173: 0_i64,
        v174: 0_i64,
        v175: 0_i64,
        v176: 0_i64,
        v177: 0_i64,
        v178: 0_i64,
        v179: 0_i64,
        v18: 0_i64,
        v180: 0_i64,
        v181: 0_i64,
        v182: 0_i64,
        v183: 0_i64,
        v184: 0_i64,
        v185: 0_i64,
        v186: 0_i64,
        v187: 0_i64,
        v188: 0_i64,
        v189: 0_i64,
        v19: 0_i64,
        v190: 0_i64,
        v191: 0_i64,
        v192: 0_i64,
        v193: 0_i64,
        v194: 0_i128,
        v195: 0_i128,
        v196: 0_i64,
        v197: 0_i64,
        v198: 0_i64,
        v199: 0_i64,
        v2: 0_i128,
        v20: 0_i64,
        v200: 0_i64,
        v201: 0_i64,
        v202: 0_i64,
        v203: 0_i64,
        v204: 0_u32,
        v205: 0_i64,
        v206: 0_i64,
        v207: 0_i64,
        v208: 0_i64,
        v209: 0_i64,
        v21: 0_i64,
        v210: 0_i64,
        v211: 0_i64,
        v212: 0_i128,
        v213: 0_i128,
        v214: 0_i64,
        v215: 0_i64,
        v216: 0_i64,
        v217: 0_i64,
        v218: 0_i64,
        v219: 0_i64,
        v22: 0_i64,
        v220: 0_i64,
        v221: 0_i64,
        v222: 0_i64,
        v223: 0_i64,
        v224: 0_i64,
        v225: 0_i64,
        v226: 0_i64,
        v227: 0_i64,
        v228: 0_i64,
        v229: 0_i64,
        v23: 0_i64,
        v230: 0_i64,
        v231: 0_i64,
        v232: 0_i64,
        v233: 0_i64,
        v234: 0_i64,
        v235: 0_i64,
        v236: 0_i64,
        v237: 0_i64,
        v238: 0_i64,
        v239: 0_i64,
        v24: 0_i64,
        v240: 0_i64,
        v241: 0_i64,
        v242: 0_i64,
        v243: 0_i64,
        v244: 0_i64,
        v245: 0_i64,
        v246: 0_i64,
        v247: 0_i64,
        v248: 0_i64,
        v249: 0_i64,
        v25: 0_i64,
        v250: 0_i64,
        v251: 0_i64,
        v252: 0_i64,
        v253: 0_i64,
        v254: 0_i64,
        v255: 0_i64,
        v256: 0_i64,
        v257: 0_i64,
        v258: 0_i64,
        v259: 0_i64,
        v26: 0_i64,
        v260: 0_i64,
        v261: 0_i64,
        v262: 0_i64,
        v263: 0_i64,
        v264: 0_i64,
        v265: 0_i64,
        v266: 0_i64,
        v267: 0_i64,
        v268: 0_i64,
        v269: 0_i64,
        v27: 0_i64,
        v270: 0_i64,
        v271: 0_i64,
        v272: 0_i64,
        v273: 0_i64,
        v274: 0_i64,
        v275: 0_i64,
        v276: 0_i64,
        v277: 0_i64,
        v278: 0_i64,
        v279: 0_i64,
        v28: 0_i64,
        v280: 0_i64,
        v281: 0_i64,
        v282: 0_i64,
        v283: 0_i64,
        v284: 0_i64,
        v285: 0_i64,
        v286: 0_i64,
        v287: 0_i64,
        v288: 0_i64,
        v289: 0_i64,
        v29: 0_i64,
        v290: 0_i64,
        v291: 0_i64,
        v292: 0_i64,
        v293: 0_i64,
        v294: 0_i64,
        v295: 0_i64,
        v296: 0_i64,
        v297: 0_i64,
        v298: 0_i64,
        v299: 0_i64,
        v3: 0_i64,
        v30: 0_i64,
        v300: 0_i64,
        v301: 0_i64,
        v302: 0_i64,
        v303: 0_i64,
        v304: 0_i64,
        v305: 0_i64,
        v306: 0_i64,
        v307: 0_i8,
        v308: 0_i64,
        v309: 0_i64,
        v31: 0_i64,
        v310: 0_i64,
        v311: 0_i64,
        v312: 0_i64,
        v313: 0_i64,
        v314: 0_i64,
        v315: 0_i64,
        v316: 0_i64,
        v317: 0_i64,
        v318: 0_i64,
        v319: 0_i64,
        v32: 0_i64,
        v320: 0_i64,
        v321: 0_i64,
        v322: 0_i64,
        v323: 0_i64,
        v324: 0_i64,
        v325: 0_i64,
        v326: 0_i64,
        v327: 0_i64,
        v328: 0_i64,
        v329: 0_i128,
        v33: 0_i64,
        v330: 0_i128,
        v331: 0_i64,
        v332: 0_i64,
        v333: 0_i64,
        v334: 0_i64,
        v335: 0_i64,
        v336: 0_i64,
        v337: 0_i64,
        v338: 0_i64,
        v339: 0_i64,
        v34: 0_i64,
        v340: 0_i64,
        v341: 0_i64,
        v342: 0_i64,
        v343: 0_i64,
        v344: 0_i64,
        v345: 0_i128,
        v346: 0_i64,
        v347: 0_i64,
        v348: 0_i64,
        v349: 0_i64,
        v35: 0_i64,
        v350: 0_i64,
        v351: 0_i64,
        v352: 0_i64,
        v353: 0_i64,
        v354: 0_i64,
        v355: 0_i64,
        v356: 0_i64,
        v357: 0_i128,
        v358: 0_i64,
        v359: 0_i64,
        v36: 0_i64,
        v360: 0_i64,
        v361: 0_i64,
        v362: 0_i64,
        v363: 0_i64,
        v364: 0_i64,
        v365: 0_i64,
        v366: 0_i64,
        v367: 0_i64,
        v368: 0_i128,
        v369: 0_i64,
        v37: 0_i64,
        v370: 0_i64,
        v371: 0_i64,
        v372: 0_i64,
        v373: 0_i32,
        v374: 0_i64,
        v375: 0_i128,
        v376: 0_i64,
        v377: 0_i64,
        v378: 0_i64,
        v379: 0_i64,
        v38: 0_i64,
        v380: 0_i64,
        v381: 0_i64,
        v382: 0_i64,
        v383: 0_i64,
        v384: 0_i64,
        v385: 0_i64,
        v386: 0_i64,
        v387: 0_i64,
        v388: 0_i64,
        v389: 0_i64,
        v39: 0_i64,
        v390: 0_i64,
        v391: 0_i64,
        v392: 0_i64,
        v393: 0_i64,
        v394: 0_i64,
        v395: 0_i64,
        v396: 0_i64,
        v397: 0_i64,
        v398: 0_i64,
        v399: 0_i128,
        v4: 0_i64,
        v40: 0_i64,
        v400: 0_i128,
        v401: 0_i64,
        v402: 0_i64,
        v403: 0_i64,
        v404: 0_i64,
        v405: 0_i64,
        v406: 0_i64,
        v407: 0_i64,
        v408: 0_i64,
        v409: 0_i64,
        v41: 0_i64,
        v410: 0_i64,
        v411: 0_i64,
        v412: 0_i64,
        v413: 0_i64,
        v414: 0_i64,
        v415: 0_i64,
        v416: 0_i64,
        v417: 0_i64,
        v418: 0_i64,
        v419: 0_i64,
        v42: 0_i64,
        v420: 0_i64,
        v421: 0_i64,
        v422: 0_i64,
        v423: 0_i64,
        v424: 0_i64,
        v425: 0_i64,
        v426: 0_i64,
        v427: 0_i64,
        v428: 0_i64,
        v429: 0_i64,
        v43: 0_i64,
        v430: 0_i64,
        v431: 0_i64,
        v432: 0_i64,
        v433: 0_i64,
        v434: 0_i64,
        v435: 0_i64,
        v436: 0_i64,
        v437: 0_i64,
        v438: 0_i64,
        v439: 0_i64,
        v44: 0_i64,
        v440: 0_i64,
        v441: 0_i64,
        v442: 0_i64,
        v443: 0_i64,
        v444: 0_i64,
        v445: 0_i64,
        v446: 0_i64,
        v447: 0_i64,
        v448: 0_i64,
        v449: 0_i64,
        v45: 0_i64,
        v450: 0_i64,
        v451: 0_i64,
        v452: 0_i64,
        v453: 0_i64,
        v454: 0_i64,
        v455: 0_i64,
        v456: 0_i64,
        v457: 0_i64,
        v458: 0_i64,
        v459: 0_i64,
        v46: 0_i64,
        v460: 0_i64,
        v461: 0_i64,
        v462: 0_i64,
        v463: 0_i64,
        v464: 0_i64,
        v465: 0_i64,
        v466: 0_i64,
        v467: 0_i64,
        v468: 0_i64,
        v469: 0_i64,
        v47: 0_i64,
        v470: 0_i64,
        v471: 0_i64,
        v472: 0_i64,
        v473: 0_i64,
        v474: 0_i64,
        v475: 0_i64,
        v476: 0_i64,
        v477: 0_i64,
        v478: 0_i64,
        v479: 0_i64,
        v48: 0_i64,
        v480: 0_i64,
        v481: 0_i64,
        v482: 0_i64,
        v483: 0_i64,
        v484: 0_i64,
        v485: 0_i64,
        v486: 0_i64,
        v487: 0_i64,
        v488: 0_i64,
        v489: 0_i64,
        v49: 0_i64,
        v490: 0_i64,
        v491: 0_i64,
        v492: 0_i64,
        v493: 0_i64,
        v494: 0_i128,
        v495: 0_i128,
        v496: 0_i64,
        v497: 0_i64,
        v498: 0_i128,
        v499: 0_i128,
        v5: 0_i64,
        v50: 0_i64,
        v500: 0_i128,
        v501: 0_i128,
        v502: 0_i128,
        v503: 0_i128,
        v504: 0_i128,
        v505: 0_i64,
        v506: 0_i64,
        v507: 0_i64,
        v508: 0_i64,
        v509: 0_i64,
        v51: 0_i64,
        v510: 0_i64,
        v511: 0_i64,
        v512: 0_i64,
        v513: 0_i64,
        v514: 0_i64,
        v515: 0_i64,
        v516: 0_i64,
        v517: 0_i128,
        v518: 0_i64,
        v519: 0_i64,
        v52: 0_i64,
        v520: 0_i128,
        v521: 0_i64,
        v522: 0_i64,
        v523: 0_i128,
        v524: 0_i128,
        v525: 0_i64,
        v526: 0_i64,
        v527: 0_i128,
        v528: 0_i128,
        v529: 0_i64,
        v53: 0_i64,
        v530: 0_i64,
        v531: 0_i64,
        v532: 0_i128,
        v533: 0_i64,
        v534: 0_i64,
        v535: 0_i64,
        v536: 0_i8,
        v537: 0_i64,
        v538: 0_i64,
        v539: 0_i64,
        v54: 0_i8,
        v540: 0_i64,
        v541: 0_i64,
        v542: 0_i64,
        v543: 0_i64,
        v544: 0_i64,
        v545: 0_i64,
        v546: 0_i64,
        v547: 0_i64,
        v548: 0_i64,
        v549: 0_i64,
        v55: 0_i64,
        v550: 0_i64,
        v551: 0_i64,
        v552: 0_i64,
        v553: 0_i64,
        v554: 0_i64,
        v555: 0_i64,
        v556: 0_i64,
        v557: 0_i64,
        v558: 0_i64,
        v559: 0_i64,
        v56: 0_i64,
        v560: 0_i64,
        v561: 0_i64,
        v562: 0_i64,
        v563: 0_i64,
        v564: 0_i64,
        v565: 0_i64,
        v566: 0_i64,
        v567: 0_i64,
        v568: 0_i64,
        v569: 0_i64,
        v57: 0_i64,
        v570: 0_i64,
        v571: 0_i64,
        v572: 0_i64,
        v573: 0_i128,
        v574: 0_i64,
        v575: 0_i64,
        v576: 0_i64,
        v577: 0_i128,
        v578: 0_i64,
        v579: 0_i64,
        v58: 0_i64,
        v580: 0_i128,
        v581: 0_i64,
        v582: 0_i128,
        v583: 0_i64,
        v584: 0_i64,
        v585: 0_i64,
        v586: 0_i64,
        v587: 0_i64,
        v588: 0_i64,
        v589: 0_i64,
        v59: 0_i64,
        v590: 0_i64,
        v591: 0_i64,
        v592: 0_i64,
        v593: 0_i128,
        v594: 0_i64,
        v595: 0_i64,
        v596: 0_i64,
        v597: 0_i64,
        v598: 0_i64,
        v599: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v600: 0_i64,
        v601: 0_i64,
        v602: 0_i128,
        v603: 0_i64,
        v604: 0_i64,
        v605: 0_i128,
        v606: 0_i128,
        v607: 0_i64,
        v608: 0_i128,
        v609: 0_i64,
        v61: 0_i128,
        v610: 0_i128,
        v611: 0_i64,
        v612: 0_i64,
        v613: 0_i64,
        v614: 0_i64,
        v615: 0_i64,
        v616: 0_i64,
        v617: 0_i64,
        v618: 0_i64,
        v619: 0_i64,
        v62: 0_i128,
        v620: 0_i64,
        v621: 0_i64,
        v622: 0_i64,
        v623: 0_i64,
        v624: 0_i64,
        v625: 0_i128,
        v626: 0_i64,
        v627: 0_i64,
        v628: 0_i64,
        v629: 0_i128,
        v63: 0_i128,
        v630: 0_i64,
        v631: 0_i64,
        v632: 0_i64,
        v633: 0_i128,
        v634: 0_i128,
        v635: 0_i64,
        v636: 0_i128,
        v637: 0_i64,
        v638: 0_i64,
        v639: 0_i64,
        v64: 0_i64,
        v640: 0_i64,
        v641: 0_i64,
        v642: 0_i64,
        v643: 0_i64,
        v644: 0_i128,
        v645: 0_i128,
        v646: 0_i128,
        v647: 0_i128,
        v648: 0_i128,
        v649: 0_i128,
        v65: 0_i64,
        v650: 0_i64,
        v651: 0_i64,
        v652: 0_i64,
        v653: 0_i64,
        v654: 0_i64,
        v655: 0_i64,
        v656: 0_i64,
        v657: 0_i64,
        v658: 0_i64,
        v659: 0_i64,
        v66: 0_i64,
        v660: 0_i64,
        v661: 0_i64,
        v662: 0_i64,
        v663: 0_i64,
        v664: 0_i64,
        v665: 0_i64,
        v666: 0_i64,
        v667: 0_i64,
        v668: 0_i64,
        v669: 0_i64,
        v67: 0_i64,
        v670: 0_i64,
        v671: 0_i64,
        v672: 0_i64,
        v673: 0_i64,
        v674: 0_i64,
        v675: 0_i64,
        v676: 0_i64,
        v677: 0_i64,
        v678: 0_i64,
        v679: 0_i64,
        v68: 0_i64,
        v680: 0_i64,
        v681: 0_i64,
        v682: 0_i64,
        v683: 0_i64,
        v684: 0_i64,
        v685: 0_i64,
        v686: 0_i64,
        v687: 0_i64,
        v688: 0_i64,
        v689: 0_i64,
        v69: 0_i64,
        v690: 0_i64,
        v691: 0_i64,
        v692: 0_i64,
        v693: 0_i64,
        v694: 0_i64,
        v695: 0_i64,
        v696: 0_i64,
        v697: 0_i64,
        v698: 0_i64,
        v699: 0_i128,
        v7: 0_i32,
        v70: 0_i64,
        v700: 0_i128,
        v701: 0_i128,
        v702: 0_i64,
        v703: 0_i64,
        v704: 0_i64,
        v705: 0_i64,
        v706: 0_i64,
        v707: 0_i64,
        v708: 0_i64,
        v709: 0_i64,
        v71: 0_i64,
        v710: 0_i64,
        v711: 0_i64,
        v712: 0_i64,
        v713: 0_i64,
        v714: 0_i64,
        v715: 0_i128,
        v716: 0_i128,
        v717: 0_i64,
        v718: 0_i64,
        v719: 0_i64,
        v72: 0_i64,
        v720: 0_i64,
        v721: 0_i64,
        v722: 0_i64,
        v723: 0_i64,
        v724: 0_i64,
        v725: 0_i64,
        v726: 0_i64,
        v727: 0_i64,
        v728: 0_i64,
        v729: 0_i64,
        v73: 0_i64,
        v730: 0_i64,
        v731: 0_i64,
        v732: 0_i64,
        v733: 0_i64,
        v734: 0_i64,
        v735: 0_i64,
        v736: 0_i64,
        v737: 0_i64,
        v738: 0_i64,
        v739: 0_i64,
        v74: 0_i64,
        v740: 0_i64,
        v741: 0_i64,
        v742: 0_i64,
        v743: 0_i64,
        v744: 0_i64,
        v745: 0_i64,
        v746: 0_i64,
        v747: 0_i64,
        v748: 0_i64,
        v749: 0_i64,
        v75: 0_i64,
        v750: 0_i64,
        v751: 0_i64,
        v752: 0_i64,
        v753: 0_i64,
        v754: 0_i64,
        v755: 0_i64,
        v756: 0_i64,
        v757: 0_i64,
        v758: 0_i64,
        v759: 0_i128,
        v76: 0_i128,
        v760: 0_i64,
        v761: 0_i64,
        v762: 0_i64,
        v763: 0_i128,
        v764: 0_i128,
        v765: 0_i128,
        v766: 0_i128,
        v767: 0_i64,
        v768: 0_i64,
        v769: 0_i128,
        v77: 0_i64,
        v770: 0_i128,
        v771: 0_i128,
        v772: 0_i64,
        v773: 0_i128,
        v774: 0_i64,
        v775: 0_i64,
        v776: 0_i64,
        v777: 0_i64,
        v778: 0_i64,
        v779: 0_i64,
        v78: 0_i64,
        v780: 0_i64,
        v781: 0_i64,
        v782: 0_i64,
        v783: 0_i64,
        v784: 0_i64,
        v785: 0_i64,
        v786: 0_i32,
        v787: 0_i32,
        v788: 0_i32,
        v789: 0_i64,
        v79: 0_i64,
        v790: 0_i64,
        v791: 0_i64,
        v792: 0_i64,
        v793: 0_i64,
        v794: 0_i128,
        v795: 0_i64,
        v796: 0_i64,
        v797: 0_i64,
        v798: 0_i64,
        v799: 0_i64,
        v8: 0_u32,
        v80: 0_i64,
        v800: 0_i64,
        v801: 0_i64,
        v802: 0_i64,
        v803: 0_i128,
        v804: 0_i64,
        v805: 0_i64,
        v806: 0_i128,
        v807: 0_i64,
        v808: 0_i64,
        v809: 0_i64,
        v81: 0_i128,
        v810: 0_i128,
        v811: 0_i128,
        v812: 0_i64,
        v813: 0_i64,
        v814: 0_i128,
        v815: 0_i64,
        v816: 0_i64,
        v817: 0_i64,
        v818: 0_i64,
        v819: 0_i64,
        v82: 0_i128,
        v820: 0_i64,
        v821: 0_i64,
        v822: 0_i64,
        v823: 0_i64,
        v824: 0_i64,
        v825: 0_i64,
        v826: 0_i64,
        v827: 0_i64,
        v828: 0_i128,
        v83: 0_i128,
        v830: 0_i64,
        v831: 0_i128,
        v832: 0_i64,
        v833: 0_i128,
        v834: 0_i64,
        v835: 0_i64,
        v836: 0_i128,
        v837: 0_i128,
        v838: 0_i64,
        v839: 0_i64,
        v84: 0_i128,
        v840: 0_i32,
        v841: 0_i32,
        v842: 0_i128,
        v843: 0_i64,
        v844: 0_i64,
        v845: 0_i128,
        v846: 0_i64,
        v847: 0_i64,
        v848: 0_i128,
        v849: 0_i128,
        v85: 0_i64,
        v850: 0_i128,
        v851: 0_i128,
        v852: 0_i64,
        v853: 0_i64,
        v854: 0_i128,
        v855: 0_i8,
        v856: 0_i64,
        v857: 0_i64,
        v858: 0_i64,
        v859: 0_i64,
        v86: 0_i64,
        v860: 0_i64,
        v861: 0_i128,
        v862: 0_i64,
        v863: 0_i128,
        v864: 0_i64,
        v865: 0_i128,
        v866: 0_i64,
        v867: 0_i64,
        v868: 0_i64,
        v869: 0_i64,
        v87: 0_i128,
        v870: 0_i64,
        v871: 0_i64,
        v872: 0_i64,
        v873: 0_i64,
        v874: 0_i32,
        v875: 0_i64,
        v876: 0_i64,
        v877: 0_i64,
        v878: 0_i64,
        v879: 0_i64,
        v88: 0_i64,
        v880: 0_i64,
        v881: 0_u64,
        v882: 0_i64,
        v883: 0_i128,
        v884: 0_i64,
        v885: 0_i64,
        v886: 0_u32,
        v887: 0_i64,
        v888: 0_i32,
        v889: 0_u64,
        v89: 0_i64,
        v890: 0_i64,
        v891: 0_i64,
        v892: 0_i128,
        v893: 0_i64,
        v894: 0_i64,
        v895: 0_i64,
        v896: 0_i128,
        v897: 0_i64,
        v898: 0_i64,
        v899: 0_i64,
        v9: 0_i64,
        v90: 0_i64,
        v900: 0_i64,
        v901: 0_i64,
        v902: 0_i64,
        v903: 0_i128,
        v904: 0_i128,
        v905: 0_i128,
        v906: 0_i64,
        v907: 0_i64,
        v908: 0_u32,
        v909: 0_i64,
        v91: 0_i64,
        v910: 0_i64,
        v911: 0_i64,
        v912: 0_i64,
        v913: 0_i64,
        v914: 0_i64,
        v915: 0_i64,
        v916: 0_i64,
        v917: 0_i64,
        v918: 0_i128,
        v919: 0_i128,
        v92: 0_i64,
        v920: 0_i128,
        v921: 0_i64,
        v922: 0_i64,
        v923: 0_i64,
        v924: 0_i64,
        v925: 0_i128,
        v926: 0_i128,
        v927: 0_i64,
        v928: 0_i64,
        v929: 0_u32,
        v93: 0_i64,
        v930: 0_i64,
        v931: 0_i64,
        v932: 0_i64,
        v933: 0_i64,
        v934: 0_i128,
        v935: 0_i128,
        v936: 0_i128,
        v937: 0_i64,
        v938: 0_i128,
        v939: 0_i128,
        v94: 0_i64,
        v940: 0_i128,
        v941: 0_i128,
        v942: 0_i64,
        v943: 0_i64,
        v944: 0_i64,
        v945: 0_i128,
        v946: 0_i128,
        v947: 0_i128,
        v948: 0_i64,
        v949: 0_i64,
        v95: 0_i64,
        v950: 0_i64,
        v951: 0_i64,
        v952: 0_i64,
        v953: 0_i64,
        v954: 0_i64,
        v955: 0_i64,
        v956: 0_i64,
        v957: 0_i64,
        v958: 0_i64,
        v959: 0_i64,
        v96: 0_i128,
        v960: 0_i64,
        v961: 0_i64,
        v962: 0_i64,
        v963: 0_i128,
        v964: 0_i64,
        v965: 0_i64,
        v966: 0_i64,
        v967: 0_i128,
        v968: 0_i64,
        v969: 0_i64,
        v97: 0_i64,
        v970: 0_i64,
        v971: 0_i64,
        v972: 0_i128,
        v973: 0_i64,
        v974: 0_i64,
        v975: 0_i64,
        v976: 0_i64,
        v977: 0_i128,
        v978: 0_i64,
        v979: 0_i64,
        v98: 0_i64,
        v980: 0_i64,
        v981: 0_i64,
        v982: 0_i128,
        v983: 0_i64,
        v984: 0_i64,
        v985: 0_i64,
        v986: 0_i64,
        v987: 0_i64,
        v988: 0_i64,
        v989: 0_i128,
        v99: 0_i64,
        v990: 0_i128,
        v991: 0_i64,
        v992: 0_i64,
        v993: 0_i64,
        v994: 0_i64,
        v995: 0_i64,
        v996: 0_i64,
        v997: 0_i64,
        v998: 0_i64,
        v999: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_cc9c80_part0(&mut l, _pc),
            1 => sub_cc9c80_part1(&mut l, _pc),
            2 => sub_cc9c80_part2(&mut l, _pc),
            3 => sub_cc9c80_part3(&mut l, _pc),
            4 => sub_cc9c80_part4(&mut l, _pc),
            5 => sub_cc9c80_part5(&mut l, _pc),
            6 => sub_cc9c80_part6(&mut l, _pc),
            7 => sub_cc9c80_part7(&mut l, _pc),
            8 => sub_cc9c80_part8(&mut l, _pc),
            9 => sub_cc9c80_part9(&mut l, _pc),
            10 => sub_cc9c80_part10(&mut l, _pc),
            11 => sub_cc9c80_part11(&mut l, _pc),
            12 => sub_cc9c80_part12(&mut l, _pc),
            13 => sub_cc9c80_part13(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=native-exact | addr=0xc56c90 | size=8676B | source=crates/kr-render/src/krunker.rs:331 | panic_locs=17
// attributed_module=kr_render::post | attr_crate=kr-render | attr_source=crates/kr-render/src/post.rs:163 | confidence=high
pub fn sub_c56c90() {
    todo!()
}

// evidence=native-exact | addr=0xc59c40 | size=2187B | source=crates/kr-render/src/krunker.rs:349 | panic_locs=8
pub fn sub_c59c40() {
    todo!()
}

// evidence=retdec-exact | addr=0xc508f0 | size=500B | source=crates/kr-render/src/krunker.rs:1405
// attributed_module=kr_render::krunker | attr_crate=kr-render | attr_source=crates/kr-render/src/krunker.rs:1405 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_c508f0(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut mem: i64 = 0_i64;
    let mut result: i64 = 0_i64;
    let mut v1: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: u64 = 0_u64;
    let mut v19: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v37: i64 = 0_i64;
    let mut v38: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v40: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v42: i64 = 0_i64;
    let mut v5: i32 = 0_i32;
    let mut v6: i32 = 0_i32;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[derive(Copy, Clone)]
    enum CfgBlock {
        Entry,
        Labc50ab5,
        Labc50ac4,
        Labc50a67,
        Labc50a80,
        Labc509cd,
        Labc509e8,
        Labc509e0,
        Labc50a672,
        Labc50a18,
    }
    let mut _block = CfgBlock::Entry;
    let mut _steps: u32 = 0;
    loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break; }
        match _block {
            CfgBlock::Entry => {
                v1 = 0_i64;
                if (v1 == 0_i64) {
                    return 0_i64;
                }
                v2 = 0_i64;
                v3 = 0_i64;
                v4 = (v2.wrapping_add(v3));
                v5 = (a2 as i32);
                v6 = (a3 as i32);
                v7 = v3;
                v8 = 0_i64;
                v9 = (v2.wrapping_add(72_i64));
                if (0_i64 != -1_i64) {
                    // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
                    if (0_i64 == (v5 as i64)) {
                        if (0_i64 == (v6 as i64)) {
                            v17 = 0_i64;
                            v18 = (0_i64 as u64);
                            v15 = v17;
                            if ((v18 as i64) > v17) {
                                v19 = 0_i64;
                                mem = 0_i64;
                                if (mem == 0_i64) {
                                    panic!("allocation failed");
                                }
                                v20 = mem;
                                // *(int32_t *)mem = (int32_t)v8;
                                v21 = (v20.wrapping_add(4_i64));
                                // *(int32_t *)v21 = *(int32_t *)(v19 + 4 * v17);
                                v16 = 4_i64;
                                v10 = 4_i64;
                                v14 = 1_i64;
                                if (v9 == v4) {
                                    { _block = CfgBlock::Labc50a67; continue; }
                                } else {
                                    v22 = 0_i64;
                                    v11 = v8;
                                    v12 = v9;
                                    v13 = 1_i64;
                                    { _block = CfgBlock::Labc509cd; continue; }
                                }
                            } else {
                                { _block = CfgBlock::Labc50ac4; continue; }
                            }
                        }
                    }
                }
                // v7 -= 72;
                v23 = (v8.wrapping_add(1_i64));
                result = 0_i64;
                while (v7 != 0_i64) {
                    v24 = v9;
                    v8 = v23;
                    v9 = (v24.wrapping_add(72_i64));
                    if (0_i64 != -1_i64) {
                        // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
                        if (0_i64 == (v5 as i64)) {
                            if (0_i64 == (v6 as i64)) {
                                v17 = 0_i64;
                                v18 = (0_i64 as u64);
                                v15 = v17;
                                if ((v18 as i64) > v17) {
                                    v19 = 0_i64;
                                    mem = 0_i64;
                                    if (mem == 0_i64) {
                                        panic!("allocation failed");
                                    }
                                    v20 = mem;
                                    // *(int32_t *)mem = (int32_t)v8;
                                    v21 = (v20.wrapping_add(4_i64));
                                    // *(int32_t *)v21 = *(int32_t *)(v19 + 4 * v17);
                                    v16 = 4_i64;
                                    v10 = 4_i64;
                                    v14 = 1_i64;
                                    if (v9 == v4) {
                                        { _block = CfgBlock::Labc50a67; continue; }
                                    } else {
                                        v22 = 0_i64;
                                        v11 = v8;
                                        v12 = v9;
                                        v13 = 1_i64;
                                        { _block = CfgBlock::Labc509cd; continue; }
                                    }
                                } else {
                                    { _block = CfgBlock::Labc50ac4; continue; }
                                }
                            }
                        }
                    }
                    // v7 -= 72;
                    v23 = (v8.wrapping_add(1_i64));
                    result = 0_i64;
                }
                _block = CfgBlock::Labc50ab5;
                continue;
            }
            CfgBlock::Labc50ab5 => {
                return result;
                _block = CfgBlock::Labc50ac4;
                continue;
            }
            CfgBlock::Labc50ac4 => {
                panic!("index out of bounds");
                panic!("allocation failed");
                _block = CfgBlock::Labc50a67;
                continue;
            }
            CfgBlock::Labc50a67 => {
                v28 = v20;
                { _block = CfgBlock::Labc50a80; continue; }
                _block = CfgBlock::Labc50a80;
                continue;
            }
            CfgBlock::Labc50a80 => {
                v29 = v28;
                v30 = (v29.wrapping_add(8_i64));
                // function_c04810(a1, *(int32_t *)v29, *(int32_t *)(v29 + 4));
                v28 = v30;
                if (v30 != 0_i64) {
                    { _block = CfgBlock::Labc50a80; continue; }
                } else {
                    result = v30;
                    if (v10 != 0_i64) {
                        // free(mem);
                        return 0_i64;
                    }
                    { _block = CfgBlock::Labc50ab5; continue; }
                }
                _block = CfgBlock::Labc509cd;
                continue;
            }
            CfgBlock::Labc509cd => {
                v31 = v13;
                v32 = v11;
                v33 = v12;
                { _block = CfgBlock::Labc509e8; continue; }
                _block = CfgBlock::Labc509e8;
                continue;
            }
            CfgBlock::Labc509e8 => {
                v34 = v33;
                v35 = (v32.wrapping_add(1_i64));
                v36 = (v34.wrapping_add(72_i64));
                if (0_i64 == -1_i64) {
                    { _block = CfgBlock::Labc509e0; continue; }
                } else {
                    // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
                    if (0_i64 != (v5 as i64)) {
                        { _block = CfgBlock::Labc509e0; continue; }
                    } else {
                        if (0_i64 != (v6 as i64)) {
                            { _block = CfgBlock::Labc509e0; continue; }
                        } else {
                            v39 = 0_i64;
                            v27 = 0_i64;
                            v15 = v39;
                            v25 = v37;
                            v26 = v22;
                            if ((v18 as i64) > v39) {
                                v38 = v37;
                                if (v31 == v16) {
                                    // function_1b97a0(&v16, v31, 1, 4, 8, v22);
                                    v38 = 8_i64;
                                    { _block = CfgBlock::Labc50a18; continue; }
                                } else {
                                    { _block = CfgBlock::Labc50a18; continue; }
                                }
                            } else {
                                { _block = CfgBlock::Labc50ac4; continue; }
                            }
                        }
                    }
                }
                _block = CfgBlock::Labc509e0;
                continue;
            }
            CfgBlock::Labc509e0 => {
                v32 = v35;
                v33 = v36;
                v40 = v31;
                if (v36 == v4) {
                    { _block = CfgBlock::Labc50a672; continue; }
                } else {
                    { _block = CfgBlock::Labc509e8; continue; }
                }
                _block = CfgBlock::Labc50a672;
                continue;
            }
            CfgBlock::Labc50a672 => {
                v10 = v16;
                v14 = v40;
                { _block = CfgBlock::Labc50a67; continue; }
                _block = CfgBlock::Labc50a18;
                continue;
            }
            CfgBlock::Labc50a18 => {
                v41 = 0_i64;
                // *(int32_t *)(v41 + v20) = (int32_t)v35;
                // *(int32_t *)(v41 + v21) = *(int32_t *)(4 * v39 + v19);
                v42 = (v31.wrapping_add(1_i64));
                v37 = v38;
                v11 = v35;
                v12 = v36;
                v13 = v42;
                v40 = v42;
                if (v36 != v4) {
                    { _block = CfgBlock::Labc509cd; continue; }
                } else {
                    { _block = CfgBlock::Labc50a672; continue; }
                }
                break;
            }
        }
    }
    0_i64
}

// split-locals | addr=0xbb95d0 | source=crates/kr-render/src/krunker.rs:2337 | blocks=126 | chunks=4
#[allow(dead_code)]
struct LocalsBB95D0 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i32,
    a6: i32,
    dest: i64,
    i: i64,
    n: u64,
    ptr: i64,
    ptra: i64,
    ptrb: i64,
    s1: i64,
    s1a: i64,
    s1b: i64,
    src: i64,
    v10: u64,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: i64,
    v107: i64,
    v108: i64,
    v109: i128,
    v11: u64,
    v110: i64,
    v111: i128,
    v113: i64,
    v114: i32,
    v115: i64,
    v116: u64,
    v117: i64,
    v118: u64,
    v13: i64,
    v14: i64,
    v15: i128,
    v16: i128,
    v17: i64,
    v18: i128,
    v19: i64,
    v20: i128,
    v22: i32,
    v23: bool,
    v24: i64,
    v25: u64,
    v26: u64,
    v27: u64,
    v28: f32,
    v29: i64,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v36: u64,
    v37: i64,
    v38: i64,
    v39: i64,
    v40: i128,
    v41: i128,
    v42: i64,
    v43: i128,
    v44: i64,
    v46: i128,
    v48: i64,
    v49: u64,
    v50: u64,
    v51: i64,
    v52: i32,
    v54: i64,
    v55: i64,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: u64,
    v6: i64,
    v61: i64,
    v62: i64,
    v63: i128,
    v64: i128,
    v65: i64,
    v66: i128,
    v67: i64,
    v68: i128,
    v70: u64,
    v71: i32,
    v72: i64,
    v73: i64,
    v74: i32,
    v75: i32,
    v76: i32,
    v77: i32,
    v78: i64,
    v79: i64,
    v80: i64,
    v81: i64,
    v82: i64,
    v84: i8,
    v85: i64,
    v87: f64,
    v94: i128,
    v95: i128,
    v96: i128,
    v97: i128,
    v98: u64,
    v99: i64,
    _ret: i64,
}

// split-helper 1/4 | addr=0xbb95d0 | source=crates/kr-render/src/krunker.rs:2337 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_bb95d0_part0(l: &mut LocalsBB95D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1b2b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a15f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb40a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bba680 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = (((l.v94 as i64).wrapping_add(0_i64)), (l.a6 as i64));
            l.v102 = l.a1;
            let _ = sub_bb40a0(&[l.v113, l.a4]);
            return Some(if (((l.a5 as i64) != 0_i64) && ((l.v114 as i64) != 0_i64)) { 1 } else { 2 });
        }
        1 => {
            l.v114 = (0_i64 as i32);
            return Some(2);
        }
        2 => {
            l.v103 = l.a3;
            let _ = sub_bba680(&[l.v104, l.v113, ((l.a2.wrapping_add(405_i64)).wrapping_add(3_i64))]);
            return Some(if (((l.a2.wrapping_add(214_i64)).wrapping_add(1_i64)) != 0_i64) { 3 } else { 17 });
        }
        3 => {
            l.v10 = ((l.n as i64) as u64);
            l.s1 = l.src;
            l.v11 = (sub_a15f70(&[((l.a2.wrapping_add(215_i64)).wrapping_add(0_i64)), ((l.a2.wrapping_add(215_i64)).wrapping_add(1_i64)), l.src, (l.n as i64)]) as u64);
            let _ = (0_i64, ((l.v11 as i64).wrapping_shr((57_i64 as u32))));
            l.v13 = ((l.a2.wrapping_add(213_i64)).wrapping_add(0_i64));
            l.v14 = ((l.a2.wrapping_add(213_i64)).wrapping_add(1_i64));
            l.v15 = (_mm_cvtsi32_si128(&[((l.v11 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v16 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v15 as i64), (l.v15 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v17 = 0_i64;
            l.v18 = (-1_i64 as i128);
            l.v6 = 0_i64;
            return Some(4);
        }
        4 => {
            return Some(if true { 5 } else { 16 });
        }
        5 => {
            l.v19 = (l.v14 & (l.v11 as i64));
            l.v20 = (_mm_loadu_si128(&[(l.v19.wrapping_add(l.v13))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v20 as i64), (l.v16 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 6 } else { 12 });
        }
        6 => {
            l.ptr = l.v19;
            l.v96 = ((l.v16 as i64) as i128);
            let _ = (((l.v95 as i64).wrapping_add(0_i64)), l.v17);
            l.v97 = ((l.v20 as i64) as i128);
            return Some(7);
        }
        7 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, ((l.v14 & (l.v19.wrapping_add(0_i64))).wrapping_neg()));
            return Some(if (((l.v10 as i64) == (l.v13.wrapping_add(((1304_i64.wrapping_mul(0_i64)).wrapping_sub(1288_i64))))) && (bcmp(&[l.s1, (l.v13.wrapping_add(((1304_i64.wrapping_mul(0_i64)).wrapping_sub(1296_i64)))), (l.v10 as i64)]) == 0_i64)) { 8 } else { 10 });
        }
        8 => {
            l.v24 = l.s1;
            return Some(88);
        }
        9 => {
            return Some(10);
        }
        10 => {
            l.v22 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v22 = ((((((l.v22 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            l.v23 = ((if ((l.v22 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (0_i64, (l.v22 as i64));
            l.v19 = l.ptr;
            l.v16 = (_mm_load_si128(&[(l.v96 as i64)]) as i128);
            l.v17 = ((l.v95 as i64).wrapping_add(0_i64));
            l.v18 = (-1_i64 as i128);
            l.v20 = (_mm_load_si128(&[(l.v97 as i64)]) as i128);
            return Some(if (!((l.v23 as i64) != 0_i64)) { 7 } else { 11 });
        }
        11 => {
            return Some(12);
        }
        12 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v20 as i64), (l.v18 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 13 } else { 15 });
        }
        13 => {
            return Some(16);
        }
        14 => {
            return Some(15);
        }
        15 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v11 = ((l.v19.wrapping_add((l.v17.wrapping_add(16_i64)))) as u64);
            l.v17 = (l.v17 as i64).wrapping_add(16_i64);
            return Some(4);
        }
        16 => {
            l.v24 = l.s1;
            return Some(18);
        }
        17 => {
            l.v24 = l.src;
            l.v10 = ((l.n as i64) as u64);
            return Some(18);
        }
        18 => {
            l.v25 = (__readfsqword(&[4294963912_i64]) as u64);
            l.v26 = (((l.v25 as i64) ^ (((l.v25 as i64).wrapping_shl((13_i64 as u32))) ^ (((l.v25 as i64) ^ ((l.v25 as i64).wrapping_shl((13_i64 as u32)))).wrapping_shr((7_i64 as u32))))) as u64);
            l.v27 = (((l.v26 as i64) ^ ((l.v26 as i64).wrapping_shl((17_i64 as u32)))) as u64);
            let _ = __writefsqword(&[4294963912_i64, (l.v27 as i64)]);
            l.v28 = (((((l.v27 as i64).wrapping_shr((40_i64 as u32))).wrapping_mul(((0.000000059604645_f64).to_bits() as i64))).wrapping_mul(((1000000000.0_f64).to_bits() as i64))) as f32);
            l.v29 = 0_i64;
            return Some(if ((l.v28 as i64) >= ((0.0_f64).to_bits() as i64)) { 19 } else { 20 });
        }
        19 => {
            l.v29 = (l.v28 as i64);
            return Some(20);
        }
        20 => {
            l.v107 = ((l.a2.wrapping_add(280_i64)).wrapping_add(1_i64));
            l.v30 = -1_i64;
            return Some(if ((l.v28 as i64) <= ((1.8446743e19_f64).to_bits() as i64)) { 21 } else { 22 });
        }
        21 => {
            l.v30 = l.v29;
            return Some(22);
        }
        22 => {
            l.v108 = l.v30;
            let _ = ((l.dest.wrapping_add(0_i64)), l.v107);
            let _ = ((l.dest.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.dest.wrapping_add(2_i64)), l.v108);
            let _ = ((l.dest.wrapping_add(3_i64)), 0_i64);
            let _ = sub_30d440(&[(l.v109 as i64), 0_i64, l.dest]);
            return Some(if ((l.v10 as i64) != 0_i64) { 23 } else { 28 });
        }
        23 => {
            l.v31 = malloc(&[(l.v10 as i64)]);
            return Some(if ((l.v31 == 0_i64) || ({ let _ = ({ l.v32 = l.v31; (l.v32 as i64) }); ({ let _ = memcpy(&[l.v31, l.v24, (l.v10 as i64)]); ({ let _ = sub_bb40a0(&[l.v115, l.v113]); (({ l.v33 = malloc(&[(l.v10 as i64)]); (l.v33 as i64) }) == 0_i64) }) }) })) { 24 } else { 27 });
        }
        24 => {
            return Some(25);
        }
        25 => {
            let _ = sub_16c973(&[1_i64, (l.v10 as i64)]);
            return Some(118);
        }
        26 => {
            return Some(27);
        }
        27 => {
            l.v34 = l.v33;
            let _ = memcpy(&[l.v33, l.v24, (l.v10 as i64)]);
            return Some(29);
        }
        28 => {
            let _ = sub_bb40a0(&[l.v115, l.v113]);
            l.v32 = 1_i64;
            l.v34 = 1_i64;
            return Some(29);
        }
        29 => {
            l.v116 = ((l.v10 as i64) as u64);
            l.v117 = l.v34;
            l.v118 = ((l.v10 as i64) as u64);
            let _ = (0_i64, sub_a15f70(&[((l.a2.wrapping_add(215_i64)).wrapping_add(0_i64)), ((l.a2.wrapping_add(215_i64)).wrapping_add(1_i64)), l.v32, (l.v10 as i64)]));
            l.v36 = (0_i64 as u64);
            return Some(if (((l.a2.wrapping_add(214_i64)).wrapping_add(0_i64)) == 0_i64) { 30 } else { 31 });
        }
        30 => {
            let _ = ((((0_i64 as u64) >> 32) as i64), (sub_1b2b00(&[(l.a2.wrapping_add(213_i64)), (l.a2.wrapping_add(215_i64))]).wrapping_shr((32_i64 as u32))));
            return Some(31);
        }
        31 => {
            l.ptra = l.v32;
            l.v37 = ((l.a2.wrapping_add(213_i64)).wrapping_add(0_i64));
            l.v38 = ((l.a2.wrapping_add(213_i64)).wrapping_add(1_i64));
            l.v39 = ((l.v36 as i64).wrapping_shr((57_i64 as u32)));
            l.v40 = (_mm_cvtsi32_si128(&[((l.v36 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v41 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v40 as i64), (l.v40 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v42 = 0_i64;
            l.v43 = (-1_i64 as i128);
            l.v44 = 0_i64;
            l.i = 0_i64;
            return Some(32);
        }
        32 => {
            return Some(if true { 33 } else { 64 });
        }
        33 => {
            l.v6 = (l.v38 & (l.v36 as i64));
            l.v46 = (_mm_loadu_si128(&[(l.v6.wrapping_add(l.v37))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v46 as i64), (l.v41 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 35 } else { 55 });
        }
        34 => {
            l.i = (l.i as i64).wrapping_add(16_i64);
            return Some(32);
        }
        35 => {
            l.s1a = l.v24;
            let _ = (((l.v96 as i64).wrapping_add(0_i64)), l.v39);
            let _ = (((l.v95 as i64).wrapping_add(0_i64)), l.v38);
            l.v97 = ((l.v41 as i64) as i128);
            l.v101 = l.v6;
            l.v100 = l.i;
            l.v99 = l.v42;
            l.v111 = ((l.v46 as i64) as i128);
            return Some(36);
        }
        36 => {
            return Some(if true { 37 } else { 46 });
        }
        37 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            return Some(if ((l.v10 as i64) == ((l.v37.wrapping_add(-80_i64)).wrapping_sub(((163_i64.wrapping_mul((l.v38 & (l.v6.wrapping_add(0_i64))))).wrapping_sub(1_i64))))) { 38 } else { 42 });
        }
        38 => {
            l.v48 = (l.v37.wrapping_sub((163_i64.wrapping_mul((l.v38 & (l.v6.wrapping_add(0_i64)))))));
            l.v49 = ((l.v10 as i64) as u64);
            l.v50 = ((l.v10 as i64) as u64);
            l.v51 = l.v44;
            l.v52 = (({ let _ = (0_i64, [l.ptra, (l.v48.wrapping_sub(162_i64)), (l.v49 as i64)]); 0_i64 }) as i32);
            l.v44 = l.v51;
            l.v10 = ((l.v50 as i64) as u64);
            return Some(if ((l.v52 as i64) == 0_i64) { 39 } else { 41 });
        }
        39 => {
            return Some(46);
        }
        _ => None,
    }
}

// split-helper 2/4 | addr=0xbb95d0 | source=crates/kr-render/src/krunker.rs:2337 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_bb95d0_part1(l: &mut LocalsBB95D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bbbb70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            return Some(42);
        }
        42 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            l.v24 = l.s1a;
            l.v39 = ((l.v96 as i64).wrapping_add(0_i64));
            l.v38 = ((l.v95 as i64).wrapping_add(0_i64));
            l.v41 = (_mm_load_si128(&[(l.v97 as i64)]) as i128);
            l.v43 = (-1_i64 as i128);
            l.v6 = l.v101;
            l.i = l.v100;
            l.v42 = l.v99;
            l.v46 = (_mm_load_si128(&[(l.v111 as i64)]) as i128);
            return Some(if (0_i64 == 0_i64) { 43 } else { 45 });
        }
        43 => {
            return Some(56);
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(36);
        }
        46 => {
            l.v6 = (l.v48.wrapping_sub(160_i64));
            let _ = memcpy(&[l.dest, (l.v48.wrapping_sub(160_i64)), 0_i64]);
            let _ = memcpy(&[(l.v48.wrapping_sub(160_i64)), l.v115, 1216_i64]);
            let _ = ((l.v48.wrapping_sub(8_i64)), 0_i64);
            let _ = ((l.v48.wrapping_sub(7_i64)), 0_i64);
            let _ = ((l.v48.wrapping_sub(6_i64)), 0_i64);
            let _ = ((l.v48.wrapping_sub(5_i64)), (l.v109 as i64));
            let _ = ((l.v48.wrapping_sub(3_i64)), l.v110);
            let _ = ((l.v48.wrapping_sub(2_i64)), 0_i64);
            let _ = ((l.v48.wrapping_sub(8_i64)), ((l.v94 as i64).wrapping_add(0_i64)));
            return Some(if ((l.v10 as i64) != 0_i64) { 47 } else { 48 });
        }
        47 => {
            let _ = free(&[l.ptra]);
            return Some(48);
        }
        48 => {
            l.v24 = l.s1a;
            return Some(if ((l.dest.wrapping_add(0_i64)) != 2_i64) { 49 } else { 50 });
        }
        49 => {
            let _ = sub_bbbb70(&[l.dest]);
            return Some(50);
        }
        50 => {
            return Some(if ((l.v10 as i64) == 0_i64) { 51 } else { 53 });
        }
        51 => {
            return Some(71);
        }
        52 => {
            return Some(53);
        }
        53 => {
            return Some(77);
        }
        54 => {
            return Some(55);
        }
        55 => {
            return Some(56);
        }
        56 => {
            l.v23 = ((if (l.v42 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (0_i64, (l.v98 as i64));
            return Some(if ((l.v23 as i64) != 0_i64) { 57 } else { 59 });
        }
        57 => {
            return Some(64);
        }
        58 => {
            return Some(59);
        }
        59 => {
            let _ = (0_i64, _mm_movemask_epi8(&[(l.v46 as i64)]));
            return Some(if (0_i64 != 0_i64) { 60 } else { 62 });
        }
        60 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (l.v38 & (l.v6.wrapping_add(0_i64))));
            return Some(64);
        }
        61 => {
            return Some(62);
        }
        62 => {
            l.v42 = 0_i64;
            return Some(63);
        }
        63 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v36 = ((l.v6.wrapping_add((l.i.wrapping_add(16_i64)))) as u64);
            return Some(32);
        }
        64 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v46 as i64), (l.v43 as i64)])]));
            return Some(if (0_i64 == 0_i64) { 65 } else { 67 });
        }
        65 => {
            l.v98 = (0_i64 as u64);
            l.v42 = 1_i64;
            return Some(63);
        }
        66 => {
            return Some(67);
        }
        67 => {
            l.v84 = ((l.v37.wrapping_add(0_i64)) as i8);
            return Some(if ((l.v84 as i64) >= 0_i64) { 68 } else { 69 });
        }
        68 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_load_si128(&[l.v37])]));
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v84 = ((l.v37.wrapping_add(0_i64)) as i8);
            return Some(69);
        }
        69 => {
            let _ = ((l.v37.wrapping_add(0_i64)), l.v39);
            let _ = (((l.v37.wrapping_add(1_i64)).wrapping_add((l.v38 & (0_i64.wrapping_sub(16_i64))))), l.v39);
            let _ = ((l.a2.wrapping_add(214_i64)), _mm_sub_epi64(&[_mm_load_si128(&[(l.a2.wrapping_add(214_i64))]), _mm_shuffle_pd(&[_mm_cvtsi32_si128(&[((l.v84 as i64) & 1_i64)]), 0_i64, 2_i64])]));
            l.v85 = (-1304_i64.wrapping_mul(0_i64));
            let _ = (((l.v37.wrapping_add(-81_i64)).wrapping_add((l.v85.wrapping_sub(8_i64)))), (l.v10 as i64));
            let _ = (((l.v37.wrapping_add(-81_i64)).wrapping_add(({ let _d = 8_i64; if _d == 0 { 0_i64 } else { l.v85.wrapping_div(_d) } }))), l.ptra);
            let _ = (((l.v37.wrapping_add(-80_i64)).wrapping_add((l.v85.wrapping_sub(8_i64)))), (l.v10 as i64));
            let _ = memcpy(&[((l.v37.wrapping_add(-80_i64)).wrapping_sub((1304_i64.wrapping_mul(0_i64)))), l.v115, 1216_i64]);
            let _ = (((l.v37.wrapping_add(-4_i64)).wrapping_add(({ let _d = 8_i64; if _d == 0 { 0_i64 } else { l.v85.wrapping_div(_d) } }))), 0_i64);
            let _ = (((l.v37.wrapping_add(-3_i64)).wrapping_add((l.v85.wrapping_sub(8_i64)))), 8_i64);
            let _ = (((l.v37.wrapping_add(-3_i64)).wrapping_add(({ let _d = 8_i64; if _d == 0 { 0_i64 } else { l.v85.wrapping_div(_d) } }))), 0_i64);
            let _ = ((l.v37.wrapping_add((l.v85.wrapping_sub(40_i64)))), (l.v109 as i64));
            let _ = (((l.v37.wrapping_add(-1_i64)).wrapping_add((l.v85.wrapping_sub(8_i64)))), l.v110);
            let _ = (((l.v37.wrapping_add(-1_i64)).wrapping_add(({ let _d = 8_i64; if _d == 0 { 0_i64 } else { l.v85.wrapping_div(_d) } }))), 0_i64);
            let _ = ((l.v37.wrapping_add((l.v85.wrapping_sub(8_i64)))), ((l.v94 as i64).wrapping_add(0_i64)));
            return Some(if ((l.v10 as i64) == 0_i64) { 70 } else { 76 });
        }
        70 => {
            return Some(71);
        }
        71 => {
            l.v55 = 1_i64;
            l.v56 = ((l.a2.wrapping_add(280_i64)).wrapping_add(1_i64));
            return Some(if (l.v56 != ((l.a2.wrapping_add(279_i64)).wrapping_add(1_i64))) { 72 } else { 74 });
        }
        72 => {
            return Some(84);
        }
        73 => {
            return Some(74);
        }
        74 => {
            return Some(82);
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(77);
        }
        77 => {
            l.v54 = malloc(&[(l.v10 as i64)]);
            return Some(if (l.v54 == 0_i64) { 78 } else { 80 });
        }
        78 => {
            return Some(25);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/4 | addr=0xbb95d0 | source=crates/kr-render/src/krunker.rs:2337 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_bb95d0_part2(l: &mut LocalsBB95D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let int = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1b9980 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a15f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb9f10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v55 = l.v54;
            let _ = memcpy(&[l.v54, l.v24, (l.v10 as i64)]);
            l.v56 = ((l.a2.wrapping_add(280_i64)).wrapping_add(1_i64));
            return Some(if (l.v56 == ((l.a2.wrapping_add(279_i64)).wrapping_add(1_i64))) { 81 } else { 83 });
        }
        81 => {
            return Some(82);
        }
        82 => {
            let _ = sub_224400(&[((l.a2.wrapping_add(279_i64)).wrapping_add(1_i64))]);
            return Some(83);
        }
        83 => {
            return Some(84);
        }
        84 => {
            l.v57 = ((l.a2.wrapping_add(280_i64)).wrapping_add(0_i64));
            l.v58 = (3_i64.wrapping_mul(l.v56));
            let _ = ((l.v57.wrapping_add((8_i64.wrapping_mul(l.v58)))), (l.v10 as i64));
            let _ = ((l.v57.wrapping_add(((8_i64.wrapping_mul(l.v58)).wrapping_add(8_i64)))), l.v55);
            // field: Material::emissive ([f32; 4] @ +16)
            let _ = ((l.v57.wrapping_add(((8_i64.wrapping_mul(l.v58)).wrapping_add(16_i64)))), (l.v10 as i64));
            let _ = (((l.a2.wrapping_add(280_i64)).wrapping_add(1_i64)), (l.v56.wrapping_add(1_i64)));
            return Some(if (((l.a2.wrapping_add(214_i64)).wrapping_add(1_i64)) == 0_i64) { 85 } else { 87 });
        }
        85 => {
            return Some(86);
        }
        86 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(87);
        }
        87 => {
            return Some(88);
        }
        88 => {
            l.v59 = (sub_a15f70(&[((l.a2.wrapping_add(215_i64)).wrapping_add(0_i64)), ((l.a2.wrapping_add(215_i64)).wrapping_add(1_i64)), l.v24, (l.v10 as i64)]) as u64);
            let _ = (0_i64, ((l.v59 as i64).wrapping_shr((57_i64 as u32))));
            l.v61 = ((l.a2.wrapping_add(213_i64)).wrapping_add(0_i64));
            l.v62 = ((l.a2.wrapping_add(213_i64)).wrapping_add(1_i64));
            l.v63 = (_mm_cvtsi32_si128(&[((l.v59 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v64 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v63 as i64), (l.v63 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v65 = 0_i64;
            l.v66 = (-1_i64 as i128);
            return Some(89);
        }
        89 => {
            return Some(if true { 90 } else { 98 });
        }
        90 => {
            l.v67 = (l.v62 & (l.v59 as i64));
            l.v68 = (_mm_loadu_si128(&[(l.v61.wrapping_add(l.v67))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v68 as i64), (l.v64 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 91 } else { 93 });
        }
        91 => {
            return Some(98);
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(94);
        }
        94 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v68 as i64), (l.v66 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 95 } else { 97 });
        }
        95 => {
            return Some(86);
        }
        96 => {
            return Some(97);
        }
        97 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v59 = ((l.v65.wrapping_add((l.v67.wrapping_add(16_i64)))) as u64);
            l.v65 = (l.v65 as i64).wrapping_add(16_i64);
            return Some(89);
        }
        98 => {
            l.s1b = l.v24;
            l.v94 = ((l.v64 as i64) as i128);
            l.ptrb = l.v65;
            let _ = (((l.v96 as i64).wrapping_add(0_i64)), l.v67);
            l.v95 = ((l.v68 as i64) as i128);
            return Some(99);
        }
        99 => {
            return Some(if true { 100 } else { 109 });
        }
        100 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, ((l.v62 & (l.v67.wrapping_add(0_i64))).wrapping_neg()));
            return Some(if ((l.v10 as i64) == (l.v61.wrapping_add(((1304_i64.wrapping_mul(0_i64)).wrapping_sub(1288_i64))))) { 101 } else { 105 });
        }
        101 => {
            l.v70 = ((l.v61.wrapping_add((1304_i64.wrapping_mul(0_i64)))) as u64);
            return Some(if (bcmp(&[l.s1b, ((l.v70 as i64).wrapping_sub(1296_i64)), (l.v10 as i64)]) == 0_i64) { 102 } else { 104 });
        }
        102 => {
            return Some(109);
        }
        103 => {
            return Some(104);
        }
        104 => {
            return Some(105);
        }
        105 => {
            l.v71 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v71 = ((((((l.v71 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            l.v23 = ((if ((l.v71 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (0_i64, (l.v71 as i64));
            l.v67 = ((l.v96 as i64).wrapping_add(0_i64));
            l.v24 = l.s1b;
            l.v64 = (_mm_load_si128(&[(l.v94 as i64)]) as i128);
            l.v65 = l.ptrb;
            l.v66 = (-1_i64 as i128);
            l.v68 = (_mm_load_si128(&[(l.v95 as i64)]) as i128);
            return Some(if ((l.v23 as i64) != 0_i64) { 106 } else { 108 });
        }
        106 => {
            return Some(94);
        }
        107 => {
            return Some(108);
        }
        108 => {
            return Some(99);
        }
        109 => {
            l.v72 = l.v103;
            // field: Frame::fog ([f32; 4] @ +288)
            l.v73 = (l.v103.wrapping_add(288_i64));
            return Some(if (l.v73 == 0_i64) { 110 } else { 111 });
        }
        110 => {
            l.v73 = (l.v103.wrapping_add(264_i64));
            return Some(111);
        }
        111 => {
            l.v74 = (((l.v70 as i64).wrapping_sub(16_i64)) as i32);
            l.v75 = (((l.v70 as i64).wrapping_sub(12_i64)) as i32);
            l.v76 = (((l.v74 as i64).wrapping_add((3_i64.wrapping_mul(l.v73)))) as i32);
            let _ = (((l.v70 as i64).wrapping_sub(16_i64)), (l.v76 as i64));
            l.v77 = (((l.v75 as i64).wrapping_add((2_i64.wrapping_mul(l.v73)))) as i32);
            let _ = (((l.v70 as i64).wrapping_sub(12_i64)), (l.v77 as i64));
            l.v78 = ((l.v70 as i64).wrapping_sub(48_i64));
            return Some(if (l.v78 == ((l.v70 as i64).wrapping_sub(64_i64))) { 112 } else { 113 });
        }
        112 => {
            let _ = (((l.v94 as i64).wrapping_add(0_i64)), (l.v74 as i64));
            let _ = sub_1b9980(&[((l.v70 as i64).wrapping_sub(64_i64))]);
            l.v74 = (((l.v94 as i64).wrapping_add(0_i64)) as i32);
            return Some(113);
        }
        113 => {
            let _ = ((((l.v70 as i64).wrapping_sub(56_i64)).wrapping_add((8_i64.wrapping_mul(l.v78)))), l.v72);
            let _ = (((l.v70 as i64).wrapping_sub(48_i64)), (l.v78.wrapping_add(1_i64)));
            l.v6 = ({ let _ = (({ let _ = (int(&[0_i64]), [0_i64, 0_i64, 0_i64]); 0_i64 }), [((l.v70 as i64).wrapping_sub(24_i64))]); 0_i64 });
            return Some(if (l.v6 != 0_i64) { 114 } else { 120 });
        }
        114 => {
            let _ = (((l.v94 as i64).wrapping_add(0_i64)), (l.v74 as i64));
            l.v79 = ((l.v70 as i64).wrapping_sub(32_i64));
            l.v80 = malloc(&[l.v6]);
            return Some(if (l.v80 != 0_i64) { 115 } else { 117 });
        }
        115 => {
            l.v81 = l.v80;
            let _ = memcpy(&[l.v80, l.v79, l.v6]);
            l.v74 = (((l.v94 as i64).wrapping_add(0_i64)) as i32);
            return Some(121);
        }
        116 => {
            return Some(117);
        }
        117 => {
            return Some(118);
        }
        118 => {
            l.v87 = (sub_16c973(&[1_i64, l.v6]) as f64);
            l._ret = sub_bb9f10(&[(l.v87 as i64)]);
            return None;
        }
        119 => {
            return Some(125);
        }
        _ => None,
    }
}

// split-helper 4/4 | addr=0xbb95d0 | source=crates/kr-render/src/krunker.rs:2337 | blocks=120..126
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_bb95d0_part3(l: &mut LocalsBB95D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bb8970 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v81 = 1_i64;
            return Some(121);
        }
        121 => {
            l.v82 = l.v102;
            let _ = (l.v102, l.v6);
            let _ = ((l.v82.wrapping_add(1_i64)), l.v81);
            let _ = ((l.v82.wrapping_add(2_i64)), l.v6);
            let _ = ((l.v82.wrapping_add(6_i64)), (l.v74 as i64));
            let _ = ((l.v82.wrapping_add(7_i64)), (l.v75 as i64));
            let _ = ((l.v82.wrapping_add(8_i64)), (l.v76 as i64));
            let _ = ((l.v82.wrapping_add(9_i64)), (l.v77 as i64));
            let _ = ((l.v82.wrapping_add(40_i64)), 1_i64);
            return Some(if (l.v104 != 0_i64) { 122 } else { 123 });
        }
        122 => {
            let _ = free(&[l.s1b]);
            return Some(123);
        }
        123 => {
            l._ret = sub_bb8970(&[l.v113]);
            return None;
        }
        124 => {
            return Some(125);
        }
        125 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xbb95d0 | size=2360B | source=crates/kr-render/src/krunker.rs:2337
// attributed_module=kr_render::krunker | attr_crate=kr-render | attr_source=crates/kr-render/src/krunker.rs:2337 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_bb95d0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i32, mut a6: i32) -> i64 {
    let mut l = LocalsBB95D0 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        dest: 0_i64,
        i: 0_i64,
        n: 0_u64,
        ptr: 0_i64,
        ptra: 0_i64,
        ptrb: 0_i64,
        s1: 0_i64,
        s1a: 0_i64,
        s1b: 0_i64,
        src: 0_i64,
        v10: 0_u64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i128,
        v11: 0_u64,
        v110: 0_i64,
        v111: 0_i128,
        v113: 0_i64,
        v114: 0_i32,
        v115: 0_i64,
        v116: 0_u64,
        v117: 0_i64,
        v118: 0_u64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i128,
        v16: 0_i128,
        v17: 0_i64,
        v18: 0_i128,
        v19: 0_i64,
        v20: 0_i128,
        v22: 0_i32,
        v23: false,
        v24: 0_i64,
        v25: 0_u64,
        v26: 0_u64,
        v27: 0_u64,
        v28: 0.0_f32,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v36: 0_u64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v40: 0_i128,
        v41: 0_i128,
        v42: 0_i64,
        v43: 0_i128,
        v44: 0_i64,
        v46: 0_i128,
        v48: 0_i64,
        v49: 0_u64,
        v50: 0_u64,
        v51: 0_i64,
        v52: 0_i32,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_u64,
        v6: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i128,
        v64: 0_i128,
        v65: 0_i64,
        v66: 0_i128,
        v67: 0_i64,
        v68: 0_i128,
        v70: 0_u64,
        v71: 0_i32,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i32,
        v75: 0_i32,
        v76: 0_i32,
        v77: 0_i32,
        v78: 0_i64,
        v79: 0_i64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v84: 0_i8,
        v85: 0_i64,
        v87: 0.0_f64,
        v94: 0_i128,
        v95: 0_i128,
        v96: 0_i128,
        v97: 0_i128,
        v98: 0_u64,
        v99: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_bb95d0_part0(&mut l, _pc),
            1 => sub_bb95d0_part1(&mut l, _pc),
            2 => sub_bb95d0_part2(&mut l, _pc),
            3 => sub_bb95d0_part3(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
