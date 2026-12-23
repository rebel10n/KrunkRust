// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-services/src/ingame.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=3939 | chunks=99
#[allow(dead_code)]
struct Locals863CA0 {
    a1: u64,
    a2: i64,
    a3: i64,
    a4: i128,
    a5: i128,
    a6: i128,
    i: i32,
    j: i32,
    n: i64,
    ptr: i64,
    s2: i64,
    size: i64,
    src: i64,
    v10: i64,
    v100: u64,
    v1000: i64,
    v1001: i64,
    v1002: i64,
    v1003: i64,
    v1004: i64,
    v1005: i64,
    v1006: i64,
    v1007: i64,
    v1008: i64,
    v1009: i64,
    v101: u64,
    v1010: i64,
    v1011: i64,
    v1012: i64,
    v1013: u64,
    v1014: i64,
    v1015: i64,
    v1016: u64,
    v1017: u64,
    v1018: i64,
    v1019: u64,
    v102: i64,
    v1020: u64,
    v1021: f64,
    v1022: i128,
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
    v1032: i128,
    v1033: f64,
    v1034: u64,
    v1035: f64,
    v1036: u64,
    v1037: i128,
    v1038: i64,
    v1039: i64,
    v104: i32,
    v1040: i32,
    v1041: i64,
    v1042: i64,
    v1043: i64,
    v1044: u64,
    v1045: i8,
    v1046: i8,
    v1047: i64,
    v1048: i64,
    v1049: i64,
    v105: i64,
    v1050: i8,
    v1051: i32,
    v1052: i64,
    v1053: i64,
    v1054: i64,
    v1055: i8,
    v1056: f64,
    v1057: f64,
    v1058: i64,
    v1059: i64,
    v106: i64,
    v1060: i64,
    v1061: i64,
    v1062: i64,
    v1063: i64,
    v1064: i64,
    v1065: i64,
    v1066: i64,
    v1067: i64,
    v1068: i64,
    v1069: i64,
    v107: i64,
    v1070: i64,
    v1071: i64,
    v1072: i64,
    v1073: i64,
    v1074: i64,
    v1075: i64,
    v1076: i64,
    v1077: i64,
    v1078: i128,
    v1079: i128,
    v108: i64,
    v1080: i128,
    v1081: u64,
    v1082: i64,
    v1083: i64,
    v1084: u64,
    v1085: i128,
    v1086: f64,
    v1087: i64,
    v1088: i64,
    v1089: f64,
    v109: i64,
    v1090: i64,
    v1091: i128,
    v1092: i128,
    v1093: i128,
    v1094: i64,
    v1095: i128,
    v1096: i64,
    v1097: i64,
    v1098: i64,
    v1099: u64,
    v11: i64,
    v110: i64,
    v1100: i128,
    v1101: f64,
    v1102: i64,
    v1103: i64,
    v1104: i64,
    v1105: i128,
    v1106: i64,
    v1107: i64,
    v1108: i64,
    v1109: u64,
    v111: i64,
    v1110: f64,
    v1111: i64,
    v1112: u64,
    v1113: u64,
    v1114: i128,
    v1115: i64,
    v1116: i128,
    v1117: i128,
    v1118: i128,
    v1119: i64,
    v112: u64,
    v1120: i64,
    v1121: u64,
    v1122: u64,
    v1123: i32,
    v1124: i8,
    v1125: i32,
    v1126: i64,
    v1127: i64,
    v1128: i128,
    v1129: i128,
    v113: u64,
    v1130: i64,
    v1131: i64,
    v1132: u64,
    v1133: u64,
    v1134: i128,
    v1135: f64,
    v1136: u64,
    v1137: u8,
    v1138: i8,
    v1139: f64,
    v114: i32,
    v1140: i8,
    v1141: i64,
    v1142: i128,
    v1143: i128,
    v1144: i8,
    v1145: i64,
    v1146: i64,
    v1147: i64,
    v1148: f64,
    v1149: i64,
    v115: i8,
    v1150: bool,
    v1151: u64,
    v1152: f64,
    v1153: i128,
    v1154: i64,
    v1155: i64,
    v1156: i64,
    v1157: f32,
    v1158: i64,
    v1159: i64,
    v116: i128,
    v1160: f32,
    v1161: u64,
    v1162: i128,
    v1163: f64,
    v1164: u32,
    v1165: i64,
    v1166: i64,
    v1167: i64,
    v1169: f64,
    v117: i64,
    v1170: i64,
    v1171: u64,
    v1172: i128,
    v1173: i128,
    v1174: i64,
    v1175: i64,
    v1176: i64,
    v1177: i128,
    v1179: i64,
    v118: i64,
    v1180: i32,
    v1181: i64,
    v1182: i64,
    v1183: i64,
    v1185: i64,
    v1186: i64,
    v1187: i64,
    v1188: i64,
    v1189: i64,
    v119: i64,
    v1190: i64,
    v1191: i64,
    v1192: i64,
    v1193: i64,
    v1194: i64,
    v1195: u32,
    v1196: i64,
    v1197: i8,
    v1198: i64,
    v1199: i64,
    v12: i64,
    v120: bool,
    v1200: i64,
    v1201: i64,
    v1202: i64,
    v1203: i64,
    v1204: i64,
    v1205: i64,
    v1206: i64,
    v1207: i64,
    v1208: i64,
    v1209: i64,
    v121: i64,
    v1210: i64,
    v1211: i64,
    v1212: i64,
    v1213: i64,
    v1214: i64,
    v1215: i64,
    v1216: i64,
    v1217: i64,
    v1218: i64,
    v1219: i64,
    v122: i64,
    v1220: i64,
    v1221: i64,
    v1222: f64,
    v1223: u64,
    v1224: f64,
    v1225: i64,
    v1226: i64,
    v1227: i64,
    v1228: i64,
    v1229: i64,
    v123: i64,
    v1230: i64,
    v1231: i64,
    v1232: i64,
    v1233: u8,
    v1234: i64,
    v1235: i64,
    v1236: i64,
    v1237: f64,
    v1238: i64,
    v1239: i64,
    v124: i64,
    v1240: i64,
    v1241: i64,
    v1242: i64,
    v1243: i64,
    v1244: i64,
    v1245: i64,
    v1246: i64,
    v1247: i64,
    v1248: i64,
    v1249: i64,
    v125: u64,
    v1250: i64,
    v1251: i64,
    v1252: i64,
    v1253: i64,
    v1254: i64,
    v1255: i64,
    v1256: i64,
    v1257: i64,
    v1258: i64,
    v1259: i64,
    v126: u64,
    v1260: i64,
    v1261: i64,
    v1262: i64,
    v1263: f64,
    v1264: f64,
    v1266: i128,
    v1267: i128,
    v1268: i64,
    v1269: i64,
    v127: i32,
    v1270: i128,
    v1271: i64,
    v1273: i64,
    v1275: i128,
    v1276: i128,
    v1278: i64,
    v1279: i128,
    v128: i8,
    v1280: i64,
    v1281: i64,
    v1283: i64,
    v1284: i64,
    v1286: i64,
    v1287: i128,
    v1288: i64,
    v1289: i64,
    v129: i128,
    v1290: u64,
    v1291: i64,
    v1292: i128,
    v1293: i128,
    v1294: i64,
    v1295: i64,
    v1296: i32,
    v1297: i128,
    v1299: i64,
    v13: i64,
    v130: i64,
    v1300: i64,
    v1301: i128,
    v1302: i64,
    v1303: i64,
    v1305: i64,
    v1306: u64,
    v131: i64,
    v1312: i64,
    v1313: i128,
    v1314: f64,
    v1315: i64,
    v1316: i64,
    v1317: i64,
    v1318: i64,
    v1319: i64,
    v132: i64,
    v1320: i64,
    v1321: i64,
    v1322: i64,
    v1323: i64,
    v1324: i64,
    v1325: i64,
    v1326: i64,
    v133: i64,
    v134: i64,
    v135: i64,
    v136: u64,
    v137: u64,
    v138: i64,
    v139: i32,
    v14: i64,
    v140: i8,
    v141: u64,
    v142: i128,
    v143: i64,
    v144: i64,
    v145: i64,
    v146: i64,
    v147: i64,
    v148: i64,
    v149: i64,
    v15: i64,
    v150: i64,
    v151: i64,
    v152: u64,
    v153: u64,
    v154: i64,
    v155: i32,
    v156: i8,
    v157: u64,
    v158: i64,
    v159: i128,
    v16: u64,
    v160: u64,
    v161: i64,
    v162: i64,
    v163: i64,
    v164: i64,
    v165: i64,
    v166: i64,
    v167: i64,
    v168: i64,
    v169: i64,
    v17: u64,
    v170: i64,
    v171: i64,
    v172: i64,
    v173: i64,
    v174: i128,
    v175: i64,
    v176: i64,
    v177: i64,
    v178: i64,
    v179: u64,
    v18: f64,
    v180: i64,
    v181: i64,
    v182: i64,
    v183: i64,
    v184: u64,
    v185: f64,
    v186: u64,
    v187: i128,
    v188: f64,
    v189: u64,
    v19: i64,
    v190: i128,
    v191: f64,
    v192: f32,
    v193: u64,
    v194: i128,
    v195: f64,
    v196: bool,
    v197: i64,
    v198: f64,
    v199: u64,
    v20: i64,
    v200: i64,
    v201: u64,
    v202: u64,
    v203: i128,
    v204: f64,
    v205: u64,
    v206: i128,
    v207: f64,
    v208: u64,
    v209: i128,
    v21: u64,
    v210: f64,
    v211: i128,
    v212: f64,
    v213: i64,
    v214: i64,
    v215: i64,
    v217: u64,
    v218: u64,
    v219: i64,
    v22: u8,
    v220: u64,
    v221: f64,
    v222: f64,
    v223: f64,
    v224: i128,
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
    v236: i64,
    v237: i128,
    v238: i64,
    v239: i64,
    v24: u64,
    v240: i64,
    v241: i64,
    v242: i64,
    v243: i64,
    v244: f64,
    v245: i8,
    v246: i64,
    v247: i64,
    v248: i64,
    v249: i64,
    v25: i64,
    v250: i64,
    v251: i64,
    v252: i64,
    v253: u64,
    v254: i128,
    v255: f64,
    v256: bool,
    v257: i8,
    v258: bool,
    v259: u64,
    v26: i64,
    v260: i128,
    v261: f64,
    v262: i64,
    v263: i128,
    v264: i64,
    v265: i128,
    v266: u64,
    v267: u64,
    v268: i8,
    v269: u64,
    v27: u64,
    v270: i128,
    v271: f64,
    v272: bool,
    v273: i128,
    v274: i64,
    v275: u64,
    v276: u64,
    v277: i128,
    v278: i64,
    v279: u64,
    v28: i8,
    v280: f64,
    v281: f64,
    v282: i64,
    v283: u64,
    v284: u64,
    v285: i128,
    v286: f64,
    v287: i64,
    v288: i64,
    v289: i64,
    v29: u64,
    v290: u64,
    v291: u64,
    v292: i64,
    v293: i64,
    v294: i64,
    v295: i64,
    v296: u64,
    v297: i64,
    v298: i64,
    v299: i64,
    v30: u64,
    v300: i64,
    v301: i64,
    v302: i64,
    v303: i64,
    v304: i64,
    v305: i64,
    v306: i128,
    v307: i128,
    v308: i128,
    v309: i64,
    v31: i64,
    v310: i64,
    v311: i64,
    v312: i64,
    v313: u64,
    v314: u64,
    v315: i32,
    v316: i8,
    v317: i64,
    v318: i64,
    v319: i64,
    v32: u64,
    v320: i64,
    v321: bool,
    v322: i64,
    v323: f64,
    v324: i64,
    v325: i128,
    v326: i64,
    v327: i64,
    v328: u64,
    v329: u64,
    v33: u64,
    v330: i32,
    v331: i8,
    v332: i128,
    v333: u8,
    v334: i64,
    v335: i64,
    v336: i64,
    v337: i64,
    v338: i64,
    v339: i64,
    v34: i8,
    v340: u64,
    v341: u64,
    v342: i32,
    v343: i8,
    v344: i128,
    v345: i64,
    v346: i64,
    v347: i64,
    v348: i64,
    v349: i64,
    v35: i8,
    v350: i64,
    v351: u64,
    v352: u64,
    v353: i32,
    v354: i8,
    v355: i128,
    v356: i64,
    v357: i64,
    v358: i64,
    v359: i64,
    v36: u64,
    v360: i64,
    v361: i64,
    v362: i64,
    v363: i64,
    v364: i64,
    v365: i64,
    v366: i64,
    v367: u64,
    v368: u64,
    v369: i64,
    v37: f64,
    v370: i32,
    v371: i8,
    v372: f64,
    v373: i64,
    v374: i128,
    v375: u64,
    v376: i64,
    v377: u64,
    v378: i64,
    v379: i64,
    v38: u64,
    v380: f64,
    v381: i64,
    v382: i64,
    v383: i64,
    v384: u64,
    v385: i128,
    v386: f64,
    v387: u8,
    v388: i64,
    v389: i32,
    v39: u64,
    v390: f64,
    v391: i128,
    v392: i8,
    v393: i64,
    v394: i64,
    v395: i64,
    v396: u64,
    v397: u64,
    v398: i32,
    v399: i8,
    v40: i8,
    v400: i8,
    v401: i32,
    v402: i64,
    v403: i64,
    v404: i64,
    v405: i64,
    v406: u64,
    v407: u64,
    v408: i32,
    v409: i8,
    v41: i64,
    v410: i8,
    v411: f64,
    v412: i64,
    v413: i64,
    v414: i64,
    v415: u64,
    v416: u64,
    v417: i32,
    v418: i8,
    v419: i8,
    v42: i64,
    v420: i32,
    v421: i64,
    v422: i64,
    v423: i64,
    v424: i64,
    v425: u64,
    v426: u64,
    v427: i32,
    v428: i8,
    v429: i32,
    v43: i64,
    v430: i64,
    v431: i64,
    v432: u64,
    v433: u64,
    v434: i64,
    v435: i32,
    v436: i8,
    v437: u32,
    v438: i64,
    v439: i64,
    v44: u64,
    v440: u64,
    v441: u64,
    v442: i64,
    v443: i32,
    v444: i8,
    v445: u32,
    v446: i64,
    v447: i64,
    v448: i64,
    v449: u64,
    v45: i64,
    v450: u64,
    v451: i32,
    v452: i8,
    v453: i8,
    v454: i32,
    v455: i64,
    v456: i32,
    v457: i64,
    v458: i128,
    v459: i64,
    v46: i64,
    v460: i64,
    v461: i64,
    v462: i64,
    v463: i64,
    v464: i64,
    v465: i64,
    v466: u64,
    v467: u64,
    v468: i32,
    v469: i8,
    v47: i64,
    v470: i64,
    v471: i128,
    v472: i64,
    v473: i64,
    v474: i64,
    v475: i64,
    v476: i64,
    v477: u64,
    v478: u64,
    v479: i64,
    v48: i64,
    v480: i32,
    v481: i8,
    v482: i128,
    v483: i64,
    v484: i64,
    v485: i64,
    v486: i64,
    v487: i64,
    v488: i64,
    v489: u64,
    v49: i64,
    v490: u64,
    v491: i64,
    v492: i32,
    v493: i8,
    v494: i128,
    v495: i64,
    v496: i64,
    v497: i64,
    v498: i64,
    v499: i64,
    v50: i128,
    v500: i64,
    v501: u64,
    v502: u64,
    v503: i64,
    v504: i32,
    v505: i8,
    v506: i128,
    v507: i64,
    v508: i64,
    v509: i64,
    v51: i64,
    v510: i8,
    v511: i64,
    v512: i64,
    v513: u64,
    v514: u64,
    v515: i64,
    v516: i32,
    v517: i8,
    v518: i64,
    v519: i128,
    v52: i64,
    v520: u64,
    v521: i64,
    v522: i64,
    v523: u64,
    v524: u64,
    v525: i32,
    v526: i8,
    v527: i32,
    v528: i64,
    v529: i64,
    v53: i64,
    v530: f64,
    v531: i64,
    v532: i64,
    v533: i64,
    v534: u64,
    v535: i64,
    v536: u64,
    v537: u8,
    v538: u64,
    v539: i128,
    v54: i64,
    v540: f64,
    v541: u64,
    v542: i128,
    v543: f64,
    v544: u64,
    v545: i128,
    v546: f64,
    v547: i128,
    v548: u64,
    v549: u64,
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
    v559: i128,
    v56: i64,
    v560: i64,
    v561: i64,
    v562: i64,
    v563: i128,
    v564: i64,
    v565: i128,
    v566: i128,
    v567: i64,
    v568: u64,
    v569: u64,
    v57: i64,
    v570: i64,
    v571: i32,
    v572: f64,
    v573: i8,
    v574: bool,
    v576: f64,
    v577: i64,
    v578: i128,
    v579: i64,
    v58: u64,
    v580: i64,
    v581: i64,
    v582: i64,
    v583: i64,
    v584: i64,
    v585: u64,
    v586: u64,
    v587: i64,
    v588: i32,
    v589: i8,
    v59: i64,
    v590: i128,
    v591: i64,
    v592: i64,
    v593: i64,
    v594: i64,
    v595: i64,
    v596: i64,
    v597: u64,
    v598: u64,
    v599: i32,
    v6: i64,
    v60: i64,
    v600: i8,
    v601: i64,
    v602: i64,
    v603: i64,
    v604: u64,
    v605: u64,
    v606: i32,
    v607: i8,
    v608: i64,
    v609: i128,
    v61: f64,
    v610: i64,
    v611: i64,
    v612: i64,
    v613: i64,
    v614: i64,
    v615: i64,
    v616: i64,
    v617: u64,
    v618: u64,
    v619: i32,
    v620: i8,
    v621: i64,
    v622: i128,
    v623: i64,
    v624: i64,
    v625: i64,
    v626: i64,
    v627: i64,
    v628: i64,
    v629: i64,
    v63: i64,
    v630: u64,
    v631: u64,
    v632: i32,
    v633: i8,
    v634: i64,
    v635: i128,
    v636: i64,
    v637: i64,
    v638: i64,
    v639: i64,
    v64: i32,
    v640: i64,
    v641: i64,
    v642: i64,
    v643: i64,
    v644: i64,
    v645: u64,
    v646: u64,
    v647: i32,
    v648: i8,
    v649: i64,
    v65: i64,
    v650: i128,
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
    v660: i8,
    v661: i64,
    v662: i64,
    v663: u64,
    v664: u64,
    v665: i64,
    v666: i32,
    v667: i8,
    v668: i128,
    v669: i64,
    v67: i32,
    v670: i64,
    v671: i64,
    v672: i64,
    v673: i64,
    v674: i64,
    v675: u64,
    v676: u64,
    v677: i64,
    v678: i32,
    v679: i8,
    v68: f64,
    v680: i128,
    v681: i64,
    v682: i64,
    v683: i64,
    v684: i64,
    v685: i64,
    v686: i64,
    v687: u64,
    v688: u64,
    v689: i64,
    v69: u64,
    v690: i32,
    v691: i8,
    v692: i128,
    v693: i64,
    v694: i64,
    v695: i64,
    v696: u64,
    v697: u64,
    v698: i64,
    v699: i32,
    v7: i64,
    v70: f64,
    v700: f64,
    v701: i8,
    v703: f64,
    v704: i64,
    v705: i128,
    v706: i64,
    v707: i64,
    v708: i64,
    v709: i64,
    v71: i64,
    v710: i64,
    v711: i64,
    v712: u64,
    v713: u64,
    v714: i64,
    v715: i32,
    v716: i8,
    v717: i128,
    v718: i64,
    v719: i64,
    v72: i64,
    v720: i64,
    v721: i64,
    v722: i64,
    v723: i64,
    v724: u64,
    v725: u64,
    v726: i32,
    v727: i8,
    v728: i64,
    v729: i64,
    v73: i64,
    v730: i64,
    v731: u64,
    v732: u64,
    v733: i32,
    v734: i8,
    v735: i64,
    v736: i128,
    v737: i64,
    v738: i64,
    v739: i64,
    v74: i64,
    v740: i64,
    v741: i64,
    v742: i64,
    v743: i64,
    v744: u64,
    v745: u64,
    v746: i32,
    v747: i8,
    v748: i64,
    v749: i128,
    v75: i64,
    v750: i64,
    v751: i64,
    v752: i64,
    v753: i64,
    v754: i64,
    v755: i64,
    v756: i64,
    v757: u64,
    v758: u64,
    v759: i32,
    v76: i64,
    v760: i8,
    v761: i64,
    v762: i128,
    v763: i64,
    v764: i64,
    v765: i64,
    v766: f64,
    v767: i64,
    v768: i64,
    v769: u64,
    v77: i64,
    v770: u64,
    v771: i32,
    v772: i8,
    v773: u64,
    v774: f64,
    v775: f64,
    v776: i64,
    v777: i64,
    v778: i64,
    v779: i64,
    v78: f64,
    v780: i64,
    v781: i64,
    v782: i64,
    v783: i64,
    v784: u64,
    v785: u64,
    v786: i32,
    v787: i8,
    v788: i64,
    v789: u64,
    v79: f64,
    v790: i64,
    v791: u64,
    v792: f64,
    v793: i64,
    v794: i64,
    v795: i128,
    v796: i32,
    v797: i64,
    v798: i64,
    v799: f64,
    v8: i64,
    v80: i64,
    v800: i64,
    v801: i64,
    v802: u64,
    v803: u64,
    v804: i32,
    v805: f64,
    v806: i8,
    v807: i32,
    v808: i64,
    v809: i64,
    v81: i64,
    v810: i64,
    v811: i64,
    v812: u64,
    v813: u64,
    v814: i32,
    v815: i8,
    v816: i32,
    v817: i64,
    v818: i8,
    v819: i64,
    v82: i64,
    v820: i8,
    v821: i64,
    v822: i64,
    v823: f64,
    v824: i64,
    v825: i128,
    v826: i128,
    v827: i64,
    v828: i64,
    v829: i64,
    v83: i64,
    v830: i64,
    v831: i128,
    v832: i128,
    v833: i64,
    v834: i128,
    v835: i128,
    v836: i128,
    v837: i64,
    v838: i64,
    v839: i64,
    v84: f64,
    v840: i64,
    v841: i64,
    v842: i64,
    v843: u64,
    v844: u64,
    v845: i32,
    v846: i8,
    v847: i128,
    v848: i64,
    v849: i64,
    v85: i64,
    v850: i64,
    v851: i64,
    v852: i64,
    v853: i64,
    v854: i64,
    v855: i64,
    v856: i64,
    v857: u64,
    v858: i8,
    v859: i64,
    v86: i64,
    v860: i64,
    v861: u64,
    v862: u64,
    v863: i32,
    v864: i8,
    v865: i128,
    v866: i64,
    v867: i64,
    v868: i64,
    v869: i64,
    v87: i64,
    v870: i8,
    v871: f64,
    v872: bool,
    v873: i128,
    v874: i64,
    v875: i64,
    v876: u64,
    v877: u64,
    v878: i32,
    v879: i8,
    v88: i64,
    v880: i128,
    v881: i64,
    v882: i64,
    v883: i64,
    v884: i64,
    v885: i64,
    v886: i64,
    v887: u64,
    v888: u64,
    v889: i32,
    v89: i64,
    v890: i8,
    v891: i128,
    v892: i64,
    v893: i64,
    v894: i64,
    v895: i64,
    v896: i64,
    v897: i64,
    v898: u64,
    v899: u64,
    v9: i64,
    v90: i64,
    v900: i32,
    v901: i8,
    v902: i128,
    v903: i64,
    v904: i64,
    v905: i64,
    v906: i64,
    v907: i64,
    v908: i64,
    v909: i64,
    v91: i8,
    v910: i64,
    v911: i64,
    v912: i64,
    v913: i64,
    v914: i64,
    v915: i64,
    v916: i8,
    v917: i64,
    v918: i64,
    v919: u64,
    v92: u64,
    v920: u64,
    v921: i32,
    v922: i8,
    v923: i128,
    v924: i64,
    v925: i64,
    v926: i64,
    v927: i64,
    v928: i64,
    v929: i64,
    v93: i64,
    v930: i64,
    v931: i64,
    v932: i64,
    v933: i128,
    v934: i8,
    v935: i64,
    v936: i64,
    v937: i64,
    v938: i64,
    v939: u64,
    v94: i64,
    v940: u64,
    v941: i64,
    v942: i32,
    v943: i8,
    v944: i64,
    v945: i128,
    v946: i64,
    v947: i64,
    v948: i64,
    v949: i64,
    v95: i64,
    v950: i64,
    v951: i64,
    v952: i64,
    v953: i64,
    v954: i64,
    v955: u64,
    v956: i8,
    v957: i64,
    v958: i64,
    v959: i64,
    v96: u64,
    v960: i64,
    v961: u64,
    v962: u64,
    v963: i64,
    v964: i32,
    v965: i8,
    v966: i64,
    v967: i128,
    v968: i64,
    v969: i64,
    v97: u64,
    v970: i64,
    v971: i64,
    v972: i64,
    v973: i64,
    v974: i64,
    v975: i64,
    v976: i64,
    v977: u64,
    v978: i8,
    v979: i64,
    v98: i32,
    v980: i64,
    v981: i64,
    v982: i64,
    v983: u64,
    v984: u64,
    v985: i64,
    v986: i32,
    v987: i8,
    v988: i64,
    v989: i128,
    v99: i8,
    v990: i64,
    v991: i64,
    v992: i64,
    v993: i64,
    v994: i64,
    v995: i64,
    v996: i64,
    v997: i64,
    v998: i64,
    v999: i64,
}

// split-helper 1/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part0(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_82a1d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b44e90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7d780 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (__int64(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            // __m256i v1282;
            // __m256i v1285;
            // __m256i v1298;
            // __m256i v1304;
            // __m256i v1307;
            // __m256i v1310;
            // __m256i v1311;
            l.v10 = (l.a3.wrapping_sub(8_i64));
            l.v11 = l.a3;
            l.v12 = (l.a1 as i64);
            let _ = (((l.v1275 as i64).wrapping_add(0_i64)), (l.a1 as i64));
            return Some(match l.v10 {
                0_i64 => 2, /* unrecovered variant at 0x863ca0 */
                5_i64 => 16, /* unrecovered variant at 0x863ca0 */
                6_i64 => 76, /* unrecovered variant at 0x863ca0 */
                7_i64 => 82, /* unrecovered variant at 0x863ca0 */
                9_i64 => 87, /* unrecovered variant at 0x863ca0 */
                10_i64 => 122, /* unrecovered variant at 0x863ca0 */
                12_i64 => 519, /* unrecovered variant at 0x863ca0 */
                17_i64 => 533, /* unrecovered variant at 0x863ca0 */
                18_i64 => 535, /* unrecovered variant at 0x863ca0 */
                19_i64 => 557, /* unrecovered variant at 0x863ca0 */
                22_i64 => 747, /* unrecovered variant at 0x863ca0 */
                48_i64 => 766, /* unrecovered variant at 0x863ca0 */
                78_i64 => 891, /* unrecovered variant at 0x863ca0 */
                79_i64 => 924, /* unrecovered variant at 0x863ca0 */
                106_i64 => 944, /* unrecovered variant at 0x863ca0 */
                107_i64 => 968, /* unrecovered variant at 0x863ca0 */
                111_i64 => 1008, /* unrecovered variant at 0x863ca0 */
                112_i64 => 1054, /* unrecovered variant at 0x863ca0 */
                115_i64 => 3600, /* unrecovered variant at 0x863ca0 */
                122_i64 => 3602, /* unrecovered variant at 0x863ca0 */
                124_i64 => 3694, /* unrecovered variant at 0x863ca0 */
                _ => 3711, /* unrecovered default arm at 0x863ca0 */
            });
        }
        1 => {
            return Some(2);
        }
        2 => {
            return Some(if (sub_b7d780(&[0_i64]) == 0_i64) { 3 } else { 5 });
        }
        3 => {
            return None;
        }
        4 => {
            return Some(5);
        }
        5 => {
            l.v13 = (0_i64.wrapping_add(l.v12));
            return Some(if (l.v13 == -1_i64) { 6 } else { 8 });
        }
        6 => {
            return None;
        }
        7 => {
            return Some(8);
        }
        8 => {
            let _ = ((l.v12.wrapping_add(84481_i64)), 1_i64);
            l.v14 = (l.v12.wrapping_add(84072_i64));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 1_i64);
            let _ = sub_b44e90(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.s2.wrapping_add(0_i64)) == 2_i64) { 9 } else { 11 });
        }
        9 => {
            return None;
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(if ((l.s2.wrapping_add(0_i64)) != 0_i64) { 12 } else { 14 });
        }
        12 => {
            return Some(96);
        }
        13 => {
            return Some(14);
        }
        14 => {
            return Some(101);
        }
        15 => {
            return Some(16);
        }
        16 => {
            let _ = sub_82a1d0(&[(l.a1 as i64), 0_i64]);
            let _ = ((l.v12.wrapping_add(57419_i64)), 0_i64);
            l.v31 = (l.v11.wrapping_add(8_i64));
            l.v32 = (((l.v31.wrapping_add(1104_i64)) ^ -9223372036854775808_i64) as u64);
            l.v33 = (5_i64 as u64);
            return Some(if ((l.v32 as i64) >= 10_i64) { 17 } else { 18 });
        }
        17 => {
            l.v32 = (5_i64 as u64);
            return Some(18);
        }
        18 => {
            l.v34 = (1_i64 as i8);
            l.v35 = (1_i64 as i8);
            return Some(match (l.v32 as i64) {
                0_i64 => 20, /* unrecovered variant at 0x863ca0 */
                _ => 43, /* unrecovered default arm at 0x863ca0 */
            });
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(36);
        }
        21 => {
            return Some(22);
        }
        22 => {
            l.v35 = ((l.v31.wrapping_add(1112_i64)) as i8);
            return Some(45);
        }
        23 => {
            return Some(24);
        }
        24 => {
            l.v193 = ((l.v31.wrapping_add(1120_i64)) as u64);
            return Some(if ((l.v31.wrapping_add(1112_i64)) != 0_i64) { 25 } else { 26 });
        }
        25 => {
            l.v195 = ((l.v193 as i64) as f64);
            return Some(27);
        }
        26 => {
            l.v194 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v193 as i64), 0_i64]), 0_i64]) as i128);
            l.v195 = (((_mm_unpackhi_pd(&[(l.v194 as i64), (l.v194 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v194 as i64).wrapping_add(0_i64)))) as f64);
            return Some(27);
        }
        27 => {
            l.v35 = ((if ((l.v195 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as i8);
            return Some(45);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(if ((l.v31.wrapping_add(1112_i64)) != ((0.0_f64).to_bits() as i64)) { 30 } else { 32 });
        }
        30 => {
            return Some(38);
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(36);
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(if ((l.v31.wrapping_add(1112_i64)) == ((0.0_f64).to_bits() as i64)) { 35 } else { 37 });
        }
        35 => {
            return Some(36);
        }
        36 => {
            l.v35 = (0_i64 as i8);
            return Some(39);
        }
        37 => {
            return Some(38);
        }
        38 => {
            l.v35 = (1_i64 as i8);
            return Some(39);
        }
        39 => {
            return Some(45);
        }
        _ => None,
    }
}

// split-helper 2/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part1(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b765a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v35 = ((if ((l.v31.wrapping_add(((8_i64.wrapping_mul((if ((l.v31.wrapping_add(1104_i64)) == -1_i64) { 1_i64 } else { 0_i64 }))).wrapping_add(1120_i64)))) != 0_i64) { 1_i64 } else { 0_i64 }) as i8);
            return Some(45);
        }
        42 => {
            return Some(43);
        }
        43 => {
            return Some(45);
        }
        44 => {
            return Some(45);
        }
        45 => {
            let _ = ((l.v12.wrapping_add(57404_i64)), (l.v35 as i64));
            l.v383 = (l.v31.wrapping_add(1144_i64));
            return Some(if ((l.v383 ^ -9223372036854775808_i64) < 10_i64) { 46 } else { 47 });
        }
        46 => {
            l.v33 = ((l.v383 ^ -9223372036854775808_i64) as u64);
            return Some(47);
        }
        47 => {
            return Some(match (l.v33 as i64) {
                0_i64 => 49, /* unrecovered variant at 0x863ca0 */
                _ => 72, /* unrecovered default arm at 0x863ca0 */
            });
        }
        48 => {
            return Some(49);
        }
        49 => {
            return Some(65);
        }
        50 => {
            return Some(51);
        }
        51 => {
            l.v34 = ((l.v31.wrapping_add(1152_i64)) as i8);
            return Some(74);
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.v384 = ((l.v31.wrapping_add(1160_i64)) as u64);
            return Some(if ((l.v31.wrapping_add(1152_i64)) != 0_i64) { 54 } else { 55 });
        }
        54 => {
            l.v386 = ((l.v384 as i64) as f64);
            return Some(56);
        }
        55 => {
            l.v385 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v384 as i64), 0_i64]), 0_i64]) as i128);
            l.v386 = (((_mm_unpackhi_pd(&[(l.v385 as i64), (l.v385 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v385 as i64).wrapping_add(0_i64)))) as f64);
            return Some(56);
        }
        56 => {
            l.v34 = ((if ((l.v386 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as i8);
            return Some(74);
        }
        57 => {
            return Some(58);
        }
        58 => {
            return Some(if ((l.v31.wrapping_add(1152_i64)) != ((0.0_f64).to_bits() as i64)) { 59 } else { 61 });
        }
        59 => {
            return Some(67);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(65);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(if ((l.v31.wrapping_add(1152_i64)) == ((0.0_f64).to_bits() as i64)) { 64 } else { 66 });
        }
        64 => {
            return Some(65);
        }
        65 => {
            l.v34 = (0_i64 as i8);
            return Some(68);
        }
        66 => {
            return Some(67);
        }
        67 => {
            l.v34 = (1_i64 as i8);
            return Some(68);
        }
        68 => {
            return Some(74);
        }
        69 => {
            return Some(70);
        }
        70 => {
            l.v34 = ((if ((l.v31.wrapping_add(((8_i64.wrapping_mul((if (l.v383 == -1_i64) { 1_i64 } else { 0_i64 }))).wrapping_add(1160_i64)))) != 0_i64) { 1_i64 } else { 0_i64 }) as i8);
            return Some(74);
        }
        71 => {
            return Some(72);
        }
        72 => {
            return Some(74);
        }
        73 => {
            return Some(74);
        }
        74 => {
            let _ = ((l.v12.wrapping_add(57405_i64)), (l.v34 as i64));
            let _ = ((l.v12.wrapping_add(57406_i64)), (l.v34 as i64));
            return None;
        }
        75 => {
            return Some(76);
        }
        76 => {
            l.v25 = -1_i64;
            return Some(if (!(__OFSUB__(&[0_i64, (l.a3.wrapping_add(8_i64))]) != 0_i64)) { 77 } else { 78 });
        }
        77 => {
            let _ = sub_b765a0(&[0_i64, (0_i64.wrapping_add(8_i64))]);
            l.v25 = (l.v1318.wrapping_add(0_i64));
            return Some(78);
        }
        78 => {
            return Some(if ((l.v12.wrapping_add(55888_i64)) > 0_i64) { 79 } else { 80 });
        }
        79 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v12.wrapping_add(55896_i64))]); 0_i64 })]);
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part2(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_60a220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7c7f40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8740a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a07480 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a6f5a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b44e90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b47780 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68290 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70a60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7d780 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = ((l.v12.wrapping_add(55888_i64)), l.v25);
            let _ = ((l.v12.wrapping_add(55896_i64)), (l.v1318.wrapping_add(1_i64)));
            let _ = sub_8740a0(&[0_i64]);
            return None;
        }
        81 => {
            return Some(82);
        }
        82 => {
            let _ = sub_7c7f40(&[0_i64, (0_i64.wrapping_add(48_i64))]);
            let _ = sub_5946b0(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v12.wrapping_add(56432_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v50 = (_mm_loadu_si128(&[l.ptr]) as i128);
            let _ = ((l.v12.wrapping_add(56448_i64)), (l.ptr.wrapping_add(1_i64)));
            let _ = ((l.v12.wrapping_add(56432_i64)), (l.v50 as i64));
            return Some(if ((l.v12.wrapping_add(57434_i64)) != 0_i64) { 83 } else { 85 });
        }
        83 => {
            return None;
        }
        84 => {
            return Some(85);
        }
        85 => {
            l.v51 = (l.v12.wrapping_add(84064_i64));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 4_i64);
            return Some(118);
        }
        86 => {
            return Some(87);
        }
        87 => {
            return Some(if (sub_b7d780(&[0_i64]) != 0_i64) { 88 } else { 107 });
        }
        88 => {
            l.v52 = (0_i64.wrapping_add(l.v12));
            return Some(if (l.v52 == -1_i64) { 89 } else { 91 });
        }
        89 => {
            return None;
        }
        90 => {
            return Some(91);
        }
        91 => {
            let _ = ((l.v12.wrapping_add(84481_i64)), 1_i64);
            l.v53 = (l.v12.wrapping_add(84072_i64));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 1_i64);
            let _ = sub_b44e90(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.s2.wrapping_add(0_i64)) == 2_i64) { 92 } else { 94 });
        }
        92 => {
            return None;
        }
        93 => {
            return Some(94);
        }
        94 => {
            return Some(if ((l.s2.wrapping_add(0_i64)) != 0_i64) { 95 } else { 100 });
        }
        95 => {
            return Some(96);
        }
        96 => {
            return Some(if ((l.s2.wrapping_add(16_i64)) <= 0_i64) { 97 } else { 99 });
        }
        97 => {
            return None;
        }
        98 => {
            return Some(99);
        }
        99 => {
            l.v15 = (l.s2.wrapping_add(24_i64));
            return Some(105);
        }
        100 => {
            return Some(101);
        }
        101 => {
            return Some(if ((l.s2.wrapping_add(8_i64)) == 0_i64) { 102 } else { 104 });
        }
        102 => {
            return None;
        }
        103 => {
            return Some(104);
        }
        104 => {
            l.v15 = (l.s2.wrapping_add(16_i64));
            return Some(105);
        }
        105 => {
            l.v54 = l.v15;
            return Some(507);
        }
        106 => {
            return Some(107);
        }
        107 => {
            l.v7 = -9223372036854775808_i64;
            let _ = sub_b70a60(&[0_i64, 0_i64, 0_i64]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 108 } else { 109 });
        }
        108 => {
            let _ = qmemcpy(&[l.v1315, l.ptr, 0_i64]);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), -9223372036854775808_i64);
            let _ = sub_60a220(&[0_i64]);
            l.v7 = -1_i64;
            return Some(109);
        }
        109 => {
            l.v78 = (sub_b68290(&[]) as f64);
            l.v79 = (sub_1fa22b0(&[0_i64]) as f64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 1_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = sub_a07480(&[0_i64, 0_i64]);
            l.v80 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64));
            l.v6 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64));
            let _ = sub_a6f5a0(&[0_i64, 0_i64, ((0_i64.wrapping_add(0_i64)).wrapping_add(1_i64)), ((0_i64.wrapping_add(1_i64)).wrapping_add(0_i64))]);
            return Some(if (l.v6 != 0_i64) { 110 } else { 111 });
        }
        110 => {
            let _ = free(&[0_i64]);
            return Some(111);
        }
        111 => {
            l.v81 = malloc(&[0_i64]);
            return Some(if (l.v81 != 0_i64) { 112 } else { 120 });
        }
        112 => {
            l.v11 = l.v81;
            let _ = (l.v81, 25203_i64);
            l.v82 = malloc(&[0_i64]);
            return Some(if (l.v82 == 0_i64) { 113 } else { 114 });
        }
        113 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(114);
        }
        114 => {
            l.v9 = l.v82;
            l.v83 = malloc(&[0_i64]);
            return Some(if (l.v83 == 0_i64) { 115 } else { 117 });
        }
        115 => {
            return Some(2103);
        }
        116 => {
            return Some(117);
        }
        117 => {
            l.v51 = (l.v12.wrapping_add(84064_i64));
            let _ = (l.v83, 1668048247_i64);
            let _ = (l.v9, -1_i64);
            let _ = ((l.v9.wrapping_add(8_i64)), 4_i64);
            let _ = ((l.v9.wrapping_add(16_i64)), l.v83);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = ((l.v9.wrapping_add(24_i64)), 4_i64);
            let _ = ((l.v9.wrapping_add(40_i64)), l.v7);
            let _ = ((l.v9.wrapping_add(48_i64)), _mm_load_si128(&[l.v1315]));
            let _ = ((l.v9.wrapping_add(64_i64)), (l.v1315.wrapping_add(2_i64)));
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), 2_i64);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(1_i64)), l.v11);
            let _ = (((l.ptr.wrapping_add(3_i64)).wrapping_add(0_i64)), 2_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 2_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v9);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), 2_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 22_i64);
            return Some(118);
        }
        118 => {
            let _ = sub_b47780(&[0_i64, 0_i64]);
            return None;
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part3(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR128__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_60a220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_613a90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_631200 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7cca0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(1096);
        }
        121 => {
            return Some(122);
        }
        122 => {
            l.v26 = (l.a3.wrapping_add(248_i64));
            l.v27 = (5_i64 as u64);
            return Some(if ((l.v26 ^ -9223372036854775808_i64) < 10_i64) { 123 } else { 124 });
        }
        123 => {
            l.v27 = (((l.a3.wrapping_add(248_i64)) ^ -9223372036854775808_i64) as u64);
            return Some(124);
        }
        124 => {
            let _ = ((l.size.wrapping_add(0_i64)), ((l.a4 as i64).wrapping_add(0_i64)));
            return Some(match (l.v27 as i64) {
                0_i64 => 126, /* unrecovered variant at 0x863ca0 */
                _ => 229, /* unrecovered default arm at 0x863ca0 */
            });
        }
        125 => {
            return Some(126);
        }
        126 => {
            return Some(142);
        }
        127 => {
            return Some(128);
        }
        128 => {
            l.v8 = l.a2;
            l.v28 = ((l.a3.wrapping_add(256_i64)) as i8);
            return Some(146);
        }
        129 => {
            return Some(130);
        }
        130 => {
            l.v189 = ((l.a3.wrapping_add(264_i64)) as u64);
            return Some(if ((l.a3.wrapping_add(256_i64)) != 0_i64) { 131 } else { 132 });
        }
        131 => {
            l.v191 = ((l.v189 as i64) as f64);
            return Some(133);
        }
        132 => {
            l.v190 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v189 as i64), 0_i64]), 0_i64]) as i128);
            l.v191 = (((_mm_unpackhi_pd(&[(l.v190 as i64), (l.v190 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v190 as i64).wrapping_add(0_i64)))) as f64);
            return Some(133);
        }
        133 => {
            l.v8 = l.a2;
            l.v196 = ((if ((l.v191 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(227);
        }
        134 => {
            return Some(135);
        }
        135 => {
            return Some(if ((l.a3.wrapping_add(256_i64)) == ((0.0_f64).to_bits() as i64)) { 136 } else { 138 });
        }
        136 => {
            return Some(142);
        }
        137 => {
            return Some(138);
        }
        138 => {
            l.v8 = l.a2;
            return Some(144);
        }
        139 => {
            return Some(140);
        }
        140 => {
            return Some(if ((l.a3.wrapping_add(256_i64)) == ((0.0_f64).to_bits() as i64)) { 141 } else { 143 });
        }
        141 => {
            return Some(142);
        }
        142 => {
            l.v8 = l.a2;
            l.v28 = (0_i64 as i8);
            return Some(145);
        }
        143 => {
            l.v8 = l.a2;
            return Some(144);
        }
        144 => {
            l.v28 = (1_i64 as i8);
            return Some(145);
        }
        145 => {
            return Some(146);
        }
        146 => {
            let _ = (((l.a1 as i64).wrapping_add(33600_i64)), (l.v28 as i64));
            l.v262 = sub_b7cca0(&[(0_i64.wrapping_add(248_i64)), 0_i64, 0_i64]);
            return Some(if (l.v262 != 0_i64) { 147 } else { 148 });
        }
        147 => {
            let _ = sub_613a90(&[0_i64, 0_i64]);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), -9223372036854775808_i64);
            let _ = sub_60a220(&[0_i64]);
            return Some(149);
        }
        148 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), -9223372036854775808_i64);
            let _ = ((l.s2.wrapping_add(16_i64)), (l.ptr.wrapping_add(1_i64)));
            let _ = ((l.s2.wrapping_add(32_i64)), ((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)));
            let _ = (l.s2, __PAIR128__(&[((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), -9223372036854775808_i64]));
            return Some(149);
        }
        149 => {
            let _ = sub_60a220(&[(0_i64.wrapping_add(31664_i64))]);
            let _ = ((l.v12.wrapping_add(31696_i64)), (l.s2.wrapping_add(32_i64)));
            l.v263 = (l.s2 as i128);
            let _ = ((l.v12.wrapping_add(31680_i64)), (l.s2.wrapping_add(16_i64)));
            let _ = ((l.v12.wrapping_add(31664_i64)), (l.v263 as i64));
            l.v264 = sub_b7cca0(&[(0_i64.wrapping_add(248_i64)), 0_i64, 0_i64]);
            return Some(if (l.v264 != 0_i64) { 150 } else { 151 });
        }
        150 => {
            let _ = sub_613a90(&[0_i64, 0_i64]);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), -9223372036854775808_i64);
            let _ = sub_60a220(&[0_i64]);
            return Some(152);
        }
        151 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), -9223372036854775808_i64);
            let _ = ((l.s2.wrapping_add(16_i64)), (l.ptr.wrapping_add(1_i64)));
            let _ = ((l.s2.wrapping_add(32_i64)), ((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)));
            let _ = (l.s2, __PAIR128__(&[((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), -9223372036854775808_i64]));
            return Some(152);
        }
        152 => {
            let _ = sub_60a220(&[(0_i64.wrapping_add(31704_i64))]);
            let _ = ((l.v12.wrapping_add(31736_i64)), (l.s2.wrapping_add(32_i64)));
            l.v265 = (l.s2 as i128);
            let _ = ((l.v12.wrapping_add(31720_i64)), (l.s2.wrapping_add(16_i64)));
            let _ = ((l.v12.wrapping_add(31704_i64)), (l.v265 as i64));
            return Some(if ((l.v12.wrapping_add(57440_i64)) != 2_i64) { 153 } else { 156 });
        }
        153 => {
            let _ = sub_631200(&[0_i64, (0_i64.wrapping_add(57440_i64)), 0_i64, 0_i64]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) > 0_i64) { 154 } else { 155 });
        }
        154 => {
            let _ = free(&[((0_i64.wrapping_add(0_i64)).wrapping_add(1_i64))]);
            return Some(155);
        }
        155 => {
            return Some(156);
        }
        156 => {
            l.v266 = (5_i64 as u64);
            return Some(if (((l.v11.wrapping_add(88_i64)) ^ -9223372036854775808_i64) < 10_i64) { 157 } else { 158 });
        }
        157 => {
            l.v266 = (((l.v11.wrapping_add(88_i64)) ^ -9223372036854775808_i64) as u64);
            return Some(158);
        }
        158 => {
            l.v267 = ((l.size.wrapping_add(0_i64)) as u64);
            return Some(match (l.v266 as i64) {
                0_i64 => 160, /* unrecovered variant at 0x863ca0 */
                _ => 222, /* unrecovered default arm at 0x863ca0 */
            });
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part4(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_21d450 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_872e20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9c9ac0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(179);
        }
        161 => {
            return Some(162);
        }
        162 => {
            l.v268 = ((l.v11.wrapping_add(96_i64)) as i8);
            l.v9 = l.v12;
            l.v12 = (l.v12 as i64).wrapping_add(57409_i64);
            let _ = ((l.v9.wrapping_add(57409_i64)), (l.v268 as i64));
            return Some(if ((l.v268 as i64) == 0_i64) { 163 } else { 165 });
        }
        163 => {
            return Some(186);
        }
        164 => {
            return Some(165);
        }
        165 => {
            return Some(182);
        }
        166 => {
            return Some(167);
        }
        167 => {
            l.v269 = ((l.v11.wrapping_add(104_i64)) as u64);
            return Some(if ((l.v11.wrapping_add(96_i64)) != 0_i64) { 168 } else { 169 });
        }
        168 => {
            l.v271 = ((l.v269 as i64) as f64);
            return Some(170);
        }
        169 => {
            l.v270 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v269 as i64), 0_i64]), 0_i64]) as i128);
            l.v271 = (((_mm_unpackhi_pd(&[(l.v270 as i64), (l.v270 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v270 as i64).wrapping_add(0_i64)))) as f64);
            return Some(170);
        }
        170 => {
            l.v272 = ((if ((l.v271 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(217);
        }
        171 => {
            return Some(172);
        }
        172 => {
            return Some(if ((l.v11.wrapping_add(96_i64)) != ((0.0_f64).to_bits() as i64)) { 173 } else { 175 });
        }
        173 => {
            return Some(181);
        }
        174 => {
            return Some(175);
        }
        175 => {
            return Some(179);
        }
        176 => {
            return Some(177);
        }
        177 => {
            return Some(if ((l.v11.wrapping_add(96_i64)) == ((0.0_f64).to_bits() as i64)) { 178 } else { 180 });
        }
        178 => {
            return Some(179);
        }
        179 => {
            l.v9 = l.v12;
            l.v12 = (l.v12 as i64).wrapping_add(57409_i64);
            let _ = ((l.v9.wrapping_add(57409_i64)), 0_i64);
            return Some(185);
        }
        180 => {
            return Some(181);
        }
        181 => {
            l.v9 = l.v12;
            l.v12 = (l.v12 as i64).wrapping_add(57409_i64);
            let _ = ((l.v9.wrapping_add(57409_i64)), 1_i64);
            return Some(182);
        }
        182 => {
            return Some(if ((l.v9.wrapping_add(54000_i64)) == 0_i64) { 183 } else { 184 });
        }
        183 => {
            let _ = ((l.v9.wrapping_add(54000_i64)), 1_i64);
            let _ = ((l.v9.wrapping_add(54008_i64)), (l.v267 as i64));
            return Some(184);
        }
        184 => {
            return Some(185);
        }
        185 => {
            return Some(186);
        }
        186 => {
            let _ = sub_872e20(&[0_i64, (0_i64.wrapping_add(8_i64)), 0_i64]);
            return Some(if (((0_i64.wrapping_add(l.v9)) != -1_i64) && ((l.v9.wrapping_add(43694_i64)) == 0_i64)) { 187 } else { 188 });
        }
        187 => {
            let _ = sub_9c9ac0(&[(0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(l.v9)), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(188);
        }
        188 => {
            let _ = ((l.v9.wrapping_add(50968_i64)), 0_i64);
            let _ = ((l.v9.wrapping_add(54440_i64)), 0_i64);
            let _ = ((l.v9.wrapping_add(53704_i64)), 0_i64);
            let _ = ((l.v9.wrapping_add(54408_i64)), 0_i64);
            let _ = ((l.v9.wrapping_add(54424_i64)), 0_i64);
            let _ = ((l.v9.wrapping_add(31776_i64)), 0_i64);
            let _ = ((l.v9.wrapping_add(31768_i64)), 0_i64);
            let _ = ((l.v9.wrapping_add(31760_i64)), 0_i64);
            let _ = ((l.v9.wrapping_add(31752_i64)), 0_i64);
            let _ = ((l.v9.wrapping_add(54312_i64)), 0_i64);
            let _ = ((l.v9.wrapping_add(52534_i64)), 0_i64);
            let _ = memset(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v9.wrapping_add(51144_i64))]); 0_i64 }), 0_i64, 0_i64]);
            let _ = ((l.v9.wrapping_add(52512_i64)), 1_i64);
            let _ = ((l.v9.wrapping_add(51712_i64)), 0_i64);
            let _ = ((l.v9.wrapping_add(51728_i64)), 0_i64);
            let _ = ((l.v9.wrapping_add(51744_i64)), 0_i64);
            let _ = ((l.v9.wrapping_add(51760_i64)), 0_i64);
            let _ = ((l.v9.wrapping_add(51775_i64)), 0_i64);
            let _ = ((l.v9.wrapping_add(51784_i64)), 0_i64);
            let _ = ((l.v9.wrapping_add(51800_i64)), 0_i64);
            let _ = ((l.v9.wrapping_add(51816_i64)), 0_i64);
            let _ = ((l.v9.wrapping_add(51832_i64)), 0_i64);
            let _ = ((l.v9.wrapping_add(51847_i64)), 0_i64);
            let _ = ((l.v9.wrapping_add(52016_i64)), 4607182418800017408_i64);
            let _ = ((l.v9.wrapping_add(52504_i64)), 0_i64);
            return Some(if ((l.v9.wrapping_add(50936_i64)) != 0_i64) { 189 } else { 190 });
        }
        189 => {
            let _ = ((l.v9.wrapping_add(50936_i64)), 0_i64);
            return Some(190);
        }
        190 => {
            let _ = ((l.v9.wrapping_add(50928_i64)), 0_i64);
            let _ = ((l.v9.wrapping_add(51984_i64)), 0_i64);
            let _ = ((l.v9.wrapping_add(52508_i64)), 0_i64);
            let _ = ((l.v9.wrapping_add(49136_i64)), 0_i64);
            let _ = ((l.v9.wrapping_add(52024_i64)), 0_i64);
            let _ = ((l.v9.wrapping_add(52536_i64)), 0_i64);
            let _ = ((l.v9.wrapping_add(51952_i64)), 0_i64);
            let _ = ((l.v9.wrapping_add(51120_i64)), 2_i64);
            let _ = ((l.v9.wrapping_add(49152_i64)), 0_i64);
            let _ = ((l.v9.wrapping_add(52533_i64)), 0_i64);
            let _ = ((l.v9.wrapping_add(50968_i64)), 0_i64);
            let _ = ((l.v9.wrapping_add(52530_i64)), 0_i64);
            let _ = ((l.v9.wrapping_add(51904_i64)), 0_i64);
            let _ = ((l.v9.wrapping_add(51056_i64)), 0_i64);
            let _ = ((l.v9.wrapping_add(51040_i64)), 0_i64);
            let _ = ((l.v9.wrapping_add(51088_i64)), 0_i64);
            let _ = ((l.v9.wrapping_add(51104_i64)), 0_i64);
            let _ = ((l.v9.wrapping_add(51000_i64)), 0_i64);
            l.v274 = (l.v9.wrapping_add(50960_i64));
            return Some(if (l.v274 == (l.v9.wrapping_add(50944_i64))) { 191 } else { 192 });
        }
        191 => {
            let _ = sub_21d450(&[(0_i64.wrapping_add(50944_i64))]);
            return Some(192);
        }
        192 => {
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            let _ = (((l.v9.wrapping_add(50952_i64)).wrapping_add((32_i64.wrapping_mul(l.v274)))), 16_i64);
            let _ = ((l.v9.wrapping_add(50960_i64)), (l.v274.wrapping_add(1_i64)));
            l.v275 = (((l.v11.wrapping_add(288_i64)) ^ -9223372036854775808_i64) as u64);
            return Some(match (l.v275 as i64) {
                0_i64 => 194, /* unrecovered variant at 0x863ca0 */
                _ => 203, /* unrecovered default arm at 0x863ca0 */
            });
        }
        193 => {
            return Some(194);
        }
        194 => {
            l.v276 = ((l.v11.wrapping_add(304_i64)) as u64);
            return Some(if ((l.v11.wrapping_add(296_i64)) != 0_i64) { 195 } else { 196 });
        }
        195 => {
            let _ = (((l.v273 as i64).wrapping_add(0_i64)), (l.v276 as i64));
            return Some(197);
        }
        196 => {
            l.v277 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v276 as i64), 0_i64]), 0_i64]) as i128);
            l.v273 = (_mm_unpackhi_pd(&[(l.v277 as i64), (l.v277 as i64)]) as i128);
            let _ = (((l.v273 as i64).wrapping_add(0_i64)), (((l.v273 as i64).wrapping_add(0_i64)).wrapping_add(((l.v277 as i64).wrapping_add(0_i64)))));
            return Some(197);
        }
        197 => {
            return Some(205);
        }
        198 => {
            return Some(199);
        }
        199 => {
            let _ = (((l.v273 as i64).wrapping_add(0_i64)), (l.v11.wrapping_add(296_i64)));
            return Some(205);
        }
        _ => None,
    }
}

// split-helper 6/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part5(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_8292f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_874ba0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_afdcf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e17207 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f38e78 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            l.v273 = ((l.v11.wrapping_add(296_i64)) as i128);
            return Some(205);
        }
        202 => {
            return Some(203);
        }
        203 => {
            l.v273 = (0_i64 as i128);
            return Some(205);
        }
        204 => {
            return Some(205);
        }
        205 => {
            l.v278 = 9223372036854775807_i64;
            return Some(if (((l.v273 as i64).wrapping_add(0_i64)) <= ((9.223372036854775e18_f64).to_bits() as i64)) { 206 } else { 207 });
        }
        206 => {
            l.v278 = ((l.v273 as i64).wrapping_add(0_i64));
            return Some(207);
        }
        207 => {
            l.v1276 = ((l.v273 as i64) as i128);
            l.v279 = (((l.v1275 as i64).wrapping_add(0_i64)) as u64);
            let _ = sub_8292f0(&[(0_i64.wrapping_add(0_i64)), 0_i64]);
            return Some(if (((l.v279 as i64).wrapping_add(57440_i64)) == 2_i64) { 208 } else { 209 });
        }
        208 => {
            let _ = (((l.v279 as i64).wrapping_add(34088_i64)), 1_i64);
            let _ = (((l.v279 as i64).wrapping_add(34090_i64)), 1_i64);
            let _ = (((l.v279 as i64).wrapping_add(34097_i64)), 1_i64);
            let _ = (((l.v279 as i64).wrapping_add(34091_i64)), ((l.v279 as i64).wrapping_add(36436_i64)));
            let _ = (((l.v279 as i64).wrapping_add(36441_i64)), 257_i64);
            let _ = (((l.v279 as i64).wrapping_add(36443_i64)), 1_i64);
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v279 as i64).wrapping_add(36224_i64))]); 0_i64 });
            l.v9 = ((l.v279 as i64).wrapping_add(43712_i64));
            let _ = sub_e17207(&[(0_i64.wrapping_add(19232_i64)), (0_i64.wrapping_add(12080_i64)), (0_i64.wrapping_add(19888_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_afdcf0(&[(0_i64.wrapping_add(43712_i64)), 0_i64]);
            return Some(212);
        }
        209 => {
            return Some(if (((l.v279 as i64).wrapping_add(12073_i64)) != 0_i64) { 210 } else { 211 });
        }
        210 => {
            let _ = sub_874ba0(&[0_i64]);
            return Some(211);
        }
        211 => {
            return Some(212);
        }
        212 => {
            let _ = ((l.v8.wrapping_add(1544_i64)), 1_i64);
            let _ = sub_f38e78(&[(0_i64.wrapping_add(19888_i64))]);
            l.v282 = (l.v11.wrapping_add(208_i64));
            l.v7 = (l.v282 ^ -9223372036854775808_i64);
            l.v283 = (5_i64 as u64);
            return Some(if ((l.v282 ^ -9223372036854775808_i64) < 10_i64) { 213 } else { 214 });
        }
        213 => {
            l.v283 = ((l.v282 ^ -9223372036854775808_i64) as u64);
            return Some(214);
        }
        214 => {
            return Some(224);
        }
        215 => {
            return Some(216);
        }
        216 => {
            l.v272 = ((if ((l.v11.wrapping_add(((8_i64.wrapping_mul((if ((l.v11.wrapping_add(88_i64)) == -1_i64) { 1_i64 } else { 0_i64 }))).wrapping_add(104_i64)))) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(217);
        }
        217 => {
            l.v9 = l.v12;
            l.v12 = (l.v12 as i64).wrapping_add(57409_i64);
            let _ = ((l.v9.wrapping_add(57409_i64)), (if (l.v272 as i64) == 0_i64 { 1_i64 } else { 0_i64 }));
            return Some(if (!((l.v272 as i64) != 0_i64)) { 218 } else { 220 });
        }
        218 => {
            return Some(182);
        }
        219 => {
            return Some(220);
        }
        220 => {
            return Some(186);
        }
        221 => {
            return Some(222);
        }
        222 => {
            l.v9 = l.v12;
            l.v12 = (l.v12 as i64).wrapping_add(57409_i64);
            let _ = ((l.v9.wrapping_add(57409_i64)), 1_i64);
            l.v267 = ((l.size.wrapping_add(0_i64)) as u64);
            return Some(182);
        }
        223 => {
            return Some(224);
        }
        224 => {
            return Some(231);
        }
        225 => {
            return Some(226);
        }
        226 => {
            l.v8 = l.a2;
            l.v196 = ((if ((l.a3.wrapping_add((248_i64.wrapping_add(((8_i64.wrapping_mul((if (l.v26 == -1_i64) { 1_i64 } else { 0_i64 }))).wrapping_add(16_i64)))))) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(227);
        }
        227 => {
            l.v28 = ((if (l.v196 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) as i8);
            return Some(146);
        }
        228 => {
            return Some(229);
        }
        229 => {
            l.v8 = l.a2;
            l.v28 = (1_i64 as i8);
            return Some(146);
        }
        230 => {
            return Some(231);
        }
        231 => {
            return Some(match (l.v283 as i64) {
                0_i64 => 233, /* unrecovered variant at 0x863ca0 */
                _ => 516, /* unrecovered default arm at 0x863ca0 */
            });
        }
        232 => {
            return Some(233);
        }
        233 => {
            return Some(260);
        }
        234 => {
            return Some(235);
        }
        235 => {
            return Some(if ((l.v11.wrapping_add(216_i64)) != 0_i64) { 236 } else { 238 });
        }
        236 => {
            return Some(265);
        }
        237 => {
            return Some(238);
        }
        238 => {
            return Some(260);
        }
        239 => {
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part6(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_874cd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68290 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            l.v284 = ((l.v11.wrapping_add(224_i64)) as u64);
            return Some(if ((l.v11.wrapping_add(216_i64)) != 0_i64) { 241 } else { 242 });
        }
        241 => {
            l.v286 = ((l.v284 as i64) as f64);
            return Some(243);
        }
        242 => {
            l.v285 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v284 as i64), 0_i64]), 0_i64]) as i128);
            l.v286 = (((_mm_unpackhi_pd(&[(l.v285 as i64), (l.v285 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v285 as i64).wrapping_add(0_i64)))) as f64);
            return Some(243);
        }
        243 => {
            return Some(if ((l.v286 as i64) == ((0.0_f64).to_bits() as i64)) { 244 } else { 246 });
        }
        244 => {
            return Some(260);
        }
        245 => {
            return Some(246);
        }
        246 => {
            return Some(265);
        }
        247 => {
            return Some(248);
        }
        248 => {
            return Some(if ((l.v11.wrapping_add(216_i64)) == ((0.0_f64).to_bits() as i64)) { 249 } else { 251 });
        }
        249 => {
            return Some(260);
        }
        250 => {
            return Some(251);
        }
        251 => {
            return Some(265);
        }
        252 => {
            return Some(253);
        }
        253 => {
            return Some(if ((l.v11.wrapping_add(216_i64)) == ((0.0_f64).to_bits() as i64)) { 254 } else { 256 });
        }
        254 => {
            return Some(260);
        }
        255 => {
            return Some(256);
        }
        256 => {
            return Some(265);
        }
        257 => {
            return Some(258);
        }
        258 => {
            return Some(if ((l.v11.wrapping_add(((8_i64.wrapping_mul((if (l.v282 == -1_i64) { 1_i64 } else { 0_i64 }))).wrapping_add(224_i64)))) == 0_i64) { 259 } else { 264 });
        }
        259 => {
            return Some(260);
        }
        260 => {
            let _ = ((l.v1278.wrapping_add(0_i64)), -1_i64);
            l.v287 = malloc(&[0_i64]);
            return Some(if (l.v287 == 0_i64) { 261 } else { 263 });
        }
        261 => {
            return Some(3237);
        }
        262 => {
            return Some(263);
        }
        263 => {
            let _ = ((l.v287.wrapping_add(2_i64)), 13104_i64);
            let _ = (l.v287, 808464432_i64);
            let _ = (l.s2, 6_i64);
            let _ = ((l.s2.wrapping_add(8_i64)), l.v287);
            let _ = ((l.s2.wrapping_add(16_i64)), 6_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), -2_i64);
            let _ = sub_874cd0(&[(0_i64.wrapping_add(0_i64)), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(264);
        }
        264 => {
            return Some(265);
        }
        265 => {
            let _ = sub_b68290(&[]);
            l.v290 = (0_i64 as u64);
            return Some(if (((l.v1276 as i64).wrapping_add(0_i64)) >= ((0.0_f64).to_bits() as i64)) { 266 } else { 267 });
        }
        266 => {
            l.v290 = (((l.v1276 as i64).wrapping_add(0_i64)) as u64);
            return Some(267);
        }
        267 => {
            l.v6 = -1_i64;
            return Some(if (((l.v1276 as i64).wrapping_add(0_i64)) > ((1.844674407370955e19_f64).to_bits() as i64)) { 268 } else { 269 });
        }
        268 => {
            l.v290 = (-1_i64 as u64);
            return Some(269);
        }
        269 => {
            l.v291 = (((l.v1275 as i64).wrapping_add(0_i64)) as u64);
            let _ = ((((l.v1275 as i64).wrapping_add(0_i64)).wrapping_add(57296_i64)), l.v289);
            l.v292 = ((l.v291 as i64).wrapping_add(42528_i64));
            return Some(if ((l.v290 as i64) >= (l.v292.wrapping_add(32_i64))) { 270 } else { 274 });
        }
        270 => {
            l.v296 = (((l.v1275 as i64).wrapping_add(0_i64)) as u64);
            l.v8 = (((l.v1275 as i64).wrapping_add(0_i64)).wrapping_add(25712_i64));
            return Some(if (l.v8 != 0_i64) { 271 } else { 273 });
        }
        271 => {
            return Some(282);
        }
        272 => {
            return Some(273);
        }
        273 => {
            return Some(513);
        }
        274 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v293 = (l.v292.wrapping_add(24_i64));
            l.v294 = (736_i64.wrapping_mul((l.v290 as i64)));
            l.v9 = (l.v293.wrapping_add((l.v294.wrapping_add(48_i64))));
            return Some(if (l.v9 != 0_i64) { 275 } else { 509 });
        }
        275 => {
            l.v11 = (l.v293.wrapping_add((l.v294.wrapping_add(40_i64))));
            l.v295 = malloc(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v293.wrapping_add((l.v294.wrapping_add(48_i64))))]); 0_i64 })]);
            return Some(if (l.v295 == 0_i64) { 276 } else { 278 });
        }
        276 => {
            return Some(3058);
        }
        277 => {
            return Some(278);
        }
        278 => {
            l.v1290 = (l.v295 as u64);
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v6 = l.v9;
            l.v296 = (((l.v1275 as i64).wrapping_add(0_i64)) as u64);
            l.v8 = (((l.v1275 as i64).wrapping_add(0_i64)).wrapping_add(25712_i64));
            return Some(if (l.v8 == 0_i64) { 279 } else { 281 });
        }
        279 => {
            return Some(514);
        }
        _ => None,
    }
}

// split-helper 8/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part7(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_andn_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1776f90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a53 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab653 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(281);
        }
        281 => {
            return Some(282);
        }
        282 => {
            l.v11 = ((l.v296 as i64).wrapping_add(25704_i64));
            l.v297 = malloc(&[0_i64]);
            return Some(if (l.v297 == 0_i64) { 283 } else { 285 });
        }
        283 => {
            return Some(3194);
        }
        284 => {
            return Some(285);
        }
        285 => {
            l.v1289 = l.v297;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(286);
        }
        286 => {
            l.v1233 = (l.v12 as u8);
            l.v298 = 0_i64;
            return Some(if (l.v6 != -1_i64) { 287 } else { 288 });
        }
        287 => {
            l.v298 = (l.v1290 as i64);
            return Some(288);
        }
        288 => {
            let _ = ((l.v1284.wrapping_add(0_i64)), l.v298);
            return Some(if (0_i64 != 0_i64) { 289 } else { 290 });
        }
        289 => {
            let _ = (l.s2, 0_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), l.s2);
            let _ = sub_225270(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(290);
        }
        290 => {
            let _ = (((l.v1276 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            l.v299 = malloc(&[0_i64]);
            return Some(if (l.v299 == 0_i64) { 291 } else { 293 });
        }
        291 => {
            return Some(3026);
        }
        292 => {
            return Some(293);
        }
        293 => {
            l.v300 = l.v299;
            let _ = (((l.v306 as i64).wrapping_add(0_i64)), (sub_1fa22b0(&[((0_i64.wrapping_add(0_i64)).wrapping_mul(((0.0_f64).to_bits() as i64)))]).wrapping_add(((1.0_f64).to_bits() as i64))));
            let _ = (((l.v307 as i64).wrapping_add(1_i64)), ((l.v306 as i64).wrapping_add(1_i64)));
            let _ = (((l.v307 as i64).wrapping_add(0_i64)), fmax(&[((l.v306 as i64).wrapping_add(0_i64)), ((1.0_f64).to_bits() as i64)]));
            let _ = qmemcpy(&[l.v300, ("character_level".as_ptr() as i64), 15_i64]);
            l.v308 = (_mm_andn_pd(&[_mm_cmpunord_sd(&[(l.v306 as i64), (l.v306 as i64)]), (l.v307 as i64)]) as i128);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = ((l.size.wrapping_add(0_i64)), l.v8);
            return Some(if (((l.v308 as i64).wrapping_add(0_i64)) == 0_i64) { 294 } else { 295 });
        }
        294 => {
            let _ = ((((l.v1278.wrapping_add(0_i64)) as u8) as i64), 0_i64);
            let _ = ((l.v1278.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v1278.wrapping_add(2_i64)), ((l.v308 as i64).wrapping_add(0_i64)));
            return Some(327);
        }
        295 => {
            l.v1276 = ((l.v308 as i64) as i128);
            let _ = sub_1776f90(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v309 = (0_i64.wrapping_add(0_i64));
            let _ = ((((l.v1278.wrapping_add(0_i64)) as u8) as i64), 2_i64);
            let _ = ((l.v1278.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v1278.wrapping_add(2_i64)), ((l.v1276 as i64).wrapping_add(0_i64)));
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 296 } else { 326 });
        }
        296 => {
            l.v1288 = l.v9;
            l.v1291 = l.v6;
            l.v1269 = (0_i64.wrapping_add(1_i64));
            return Some(297);
        }
        297 => {
            return Some(if (2_i64 != 0_i64) { 298 } else { 324 });
        }
        298 => {
            l.v310 = (l.v309.wrapping_add(360_i64));
            let _ = (((l.v1276 as i64).wrapping_add(0_i64)), l.v309);
            l.v1295 = (l.v309.wrapping_add(626_i64));
            l.v311 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v1295))));
            l.v312 = -1_i64;
            return Some(299);
        }
        299 => {
            return Some(if (l.v311 == 0_i64) { 300 } else { 302 });
        }
        300 => {
            l.v312 = l.v1295;
            return Some(319);
        }
        301 => {
            return Some(302);
        }
        302 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v7 = (l.v310.wrapping_add(24_i64));
            l.v313 = ((l.v310.wrapping_add(16_i64)) as u64);
            l.v314 = (((l.v313 as i64).wrapping_sub(15_i64)) as u64);
            return Some(if ((l.v313 as i64) >= 15_i64) { 303 } else { 304 });
        }
        303 => {
            l.v313 = (15_i64 as u64);
            return Some(304);
        }
        304 => {
            l.v11 = ((l.v314 as i64).wrapping_neg());
            l.v315 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v310.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v315 as i64) != 0_i64) { 305 } else { 306 });
        }
        305 => {
            l.v11 = (l.v315 as i64);
            return Some(306);
        }
        306 => {
            l.v316 = (((if (l.v11 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v11 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v312 = (l.v312 as i64).wrapping_add(1_i64) as i64;
            l.v311 = (l.v311 as i64).wrapping_sub(24_i64);
            l.v310 = l.v7;
            return Some(if ((l.v316 as i64) == 1_i64) { 299 } else { 307 });
        }
        307 => {
            return Some(if ((l.v316 as i64) == 0_i64) { 308 } else { 318 });
        }
        308 => {
            l.v323 = (((l.v1276 as i64).wrapping_add(0_i64)) as f64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), ((l.v1276 as i64).wrapping_add(0_i64)));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v1269);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v312);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            l.v324 = (32_i64.wrapping_mul(l.v312));
            l.v325 = (((l.v323 as i64).wrapping_add(l.v324)) as i128);
            let _ = ((l.s2.wrapping_add(16_i64)), ((l.v323 as i64).wrapping_add((l.v324.wrapping_add(16_i64)))));
            let _ = (l.s2, (l.v325 as i64));
            let _ = qmemcpy(&[((l.v323 as i64).wrapping_add(l.v324)), l.v1278, 32_i64]);
            l.v6 = l.v1291;
            l.v8 = (l.size.wrapping_add(0_i64));
            l.v9 = l.v1288;
            return Some(if (((l.s2.wrapping_add(0_i64)) != 255_i64) && ((l.s2.wrapping_add(0_i64)) >= 3_i64)) { 309 } else { 316 });
        }
        309 => {
            return Some(if ((l.s2.wrapping_add(0_i64)) == 3_i64) { 310 } else { 311 });
        }
        310 => {
            let _ = sub_3f795d(&[(0_i64.wrapping_add(8_i64)), (0_i64.wrapping_add(16_i64))]);
            return Some(315);
        }
        311 => {
            return Some(if ((l.s2.wrapping_add(0_i64)) == 4_i64) { 312 } else { 313 });
        }
        312 => {
            let _ = sub_cd6a53(&[(0_i64.wrapping_add(8_i64))]);
            return Some(314);
        }
        313 => {
            let _ = sub_eab653(&[(0_i64.wrapping_add(8_i64))]);
            return Some(314);
        }
        314 => {
            return Some(315);
        }
        315 => {
            return Some(316);
        }
        316 => {
            return Some(329);
        }
        317 => {
            return Some(318);
        }
        318 => {
            return Some(319);
        }
        319 => {
            return Some(if (l.v1269 != 0_i64) { 320 } else { 322 });
        }
        _ => None,
    }
}

// split-helper 9/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part8(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaf5da = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            l.v1269 = (l.v1269.wrapping_sub(1_i64));
            l.v309 = (((l.v1276 as i64).wrapping_add(0_i64)).wrapping_add(((8_i64.wrapping_mul(l.v312)).wrapping_add(632_i64))));
            return Some(297);
        }
        321 => {
            return Some(322);
        }
        322 => {
            return Some(324);
        }
        323 => {
            return Some(297);
        }
        324 => {
            let _ = ((l.ptr.wrapping_add(2_i64)), ((l.v1276 as i64).wrapping_add(0_i64)));
            let _ = (((l.ptr.wrapping_add(3_i64)).wrapping_add(0_i64)), l.v312);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 15_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v300);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 15_i64);
            l.v318 = 0_i64;
            l.v317 = 3_i64;
            l.v6 = l.v1291;
            l.v8 = (l.size.wrapping_add(0_i64));
            l.v9 = l.v1288;
            return Some(328);
        }
        325 => {
            return Some(326);
        }
        326 => {
            return Some(327);
        }
        327 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 15_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v300);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 15_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), 0_i64);
            l.v317 = 4_i64;
            l.v318 = 0_i64;
            return Some(328);
        }
        328 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(l.v317)), l.v318);
            let _ = sub_eaf5da(&[0_i64, 0_i64, 0_i64]);
            return Some(329);
        }
        329 => {
            l.v319 = malloc(&[0_i64]);
            return Some(if (l.v319 == 0_i64) { 330 } else { 332 });
        }
        330 => {
            return Some(3026);
        }
        331 => {
            return Some(332);
        }
        332 => {
            l.v320 = l.v319;
            let _ = qmemcpy(&[l.v319, ("character_class".as_ptr() as i64), 15_i64]);
            l.v7 = 0_i64;
            return Some(if ((l.v1284.wrapping_add(0_i64)) != 0_i64) { 333 } else { 334 });
        }
        333 => {
            l.v7 = (l.v1284.wrapping_add(0_i64));
            return Some(335);
        }
        334 => {
            l.v9 = 7_i64;
            return Some(335);
        }
        335 => {
            l.v321 = ((if (l.v9 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (l.v9 >= 0_i64) { 336 } else { 338 });
        }
        336 => {
            return Some(341);
        }
        337 => {
            return Some(338);
        }
        338 => {
            l.v8 = 0_i64;
            return Some(339);
        }
        339 => {
            return Some(if true { 340 } else { 348 });
        }
        340 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(341);
        }
        341 => {
            return Some(if ((l.v321 as i64) != 0_i64) { 342 } else { 344 });
        }
        342 => {
            return Some(348);
        }
        343 => {
            return Some(344);
        }
        344 => {
            l.v8 = 1_i64;
            l.v322 = sub_308640(&[0_i64, 0_i64]);
            return Some(if (l.v322 != 0_i64) { 345 } else { 347 });
        }
        345 => {
            l.v11 = l.v322;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v8 = (l.size.wrapping_add(0_i64));
            return Some(349);
        }
        346 => {
            return Some(347);
        }
        347 => {
            return Some(339);
        }
        348 => {
            l.v11 = 1_i64;
            l.v9 = 0_i64;
            return Some(349);
        }
        349 => {
            let _ = ((((l.v1278.wrapping_add(0_i64)) as u8) as i64), 3_i64);
            let _ = ((l.v1278.wrapping_add(1_i64)), l.v9);
            let _ = ((l.v1278.wrapping_add(2_i64)), l.v11);
            let _ = ((l.v1278.wrapping_add(3_i64)), l.v9);
            l.v326 = (0_i64.wrapping_add(0_i64));
            l.v1291 = l.v6;
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 350 } else { 379 });
        }
        350 => {
            let _ = (((l.v1276 as i64).wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            return Some(351);
        }
        351 => {
            return Some(if (2_i64 != 0_i64) { 352 } else { 378 });
        }
        352 => {
            l.v327 = (l.v326.wrapping_add(180_i64));
            l.v1269 = l.v326;
            let _ = ((l.v1284.wrapping_add(0_i64)), (l.v326.wrapping_add(313_i64)));
            l.v6 = (3_i64.wrapping_mul((8_i64.wrapping_mul((((l.v1284.wrapping_add(0_i64)) as u32) as i64)))));
            l.v9 = -1_i64;
            return Some(353);
        }
        353 => {
            return Some(if (l.v6 == 0_i64) { 354 } else { 356 });
        }
        354 => {
            l.v9 = (l.v1284.wrapping_add(0_i64));
            return Some(373);
        }
        355 => {
            return Some(356);
        }
        356 => {
            l.v11 = (l.v327.wrapping_add(12_i64));
            l.v328 = ((l.v327.wrapping_add(2_i64)) as u64);
            l.v329 = (((l.v328 as i64).wrapping_sub(15_i64)) as u64);
            return Some(if ((l.v328 as i64) >= 15_i64) { 357 } else { 358 });
        }
        357 => {
            l.v328 = (15_i64 as u64);
            return Some(358);
        }
        358 => {
            l.v7 = ((l.v329 as i64).wrapping_neg());
            l.v330 = (memcmp(&[0_i64, ({ let _ = (0_i64, [(l.v327.wrapping_add(1_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v330 as i64) != 0_i64) { 359 } else { 360 });
        }
        359 => {
            l.v7 = (l.v330 as i64);
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part9(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a53 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab653 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaf5da = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            l.v331 = (((if (l.v7 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v7 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v9 = (l.v9 as i64).wrapping_add(1_i64) as i64;
            l.v6 = (l.v6 as i64).wrapping_sub(24_i64);
            l.v327 = l.v11;
            return Some(if ((l.v331 as i64) == 1_i64) { 353 } else { 361 });
        }
        361 => {
            return Some(if ((l.v331 as i64) == 0_i64) { 362 } else { 372 });
        }
        362 => {
            l.v6 = l.v1269;
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v1269);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), ((l.v1276 as i64).wrapping_add(0_i64)));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v9);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            l.v9 = (l.v9 as i64).wrapping_mul(32_i64);
            l.v332 = ((l.v6.wrapping_add(l.v9)) as i128);
            let _ = ((l.s2.wrapping_add(16_i64)), (l.v6.wrapping_add((l.v9.wrapping_add(16_i64)))));
            let _ = (l.s2, (l.v332 as i64));
            let _ = qmemcpy(&[(l.v6.wrapping_add(l.v9)), l.v1278, 32_i64]);
            l.v8 = (l.size.wrapping_add(0_i64));
            l.v333 = ((l.v1233 as i64) as u8);
            return Some(if (((l.s2.wrapping_add(0_i64)) != 255_i64) && ((l.s2.wrapping_add(0_i64)) >= 3_i64)) { 363 } else { 370 });
        }
        363 => {
            return Some(if ((l.s2.wrapping_add(0_i64)) == 3_i64) { 364 } else { 365 });
        }
        364 => {
            let _ = sub_3f795d(&[(0_i64.wrapping_add(8_i64)), (0_i64.wrapping_add(16_i64))]);
            return Some(369);
        }
        365 => {
            return Some(if ((l.s2.wrapping_add(0_i64)) == 4_i64) { 366 } else { 367 });
        }
        366 => {
            let _ = sub_cd6a53(&[(0_i64.wrapping_add(8_i64))]);
            return Some(368);
        }
        367 => {
            let _ = sub_eab653(&[(0_i64.wrapping_add(8_i64))]);
            return Some(368);
        }
        368 => {
            return Some(369);
        }
        369 => {
            return Some(370);
        }
        370 => {
            return Some(381);
        }
        371 => {
            return Some(372);
        }
        372 => {
            return Some(373);
        }
        373 => {
            return Some(if (((l.v1276 as i64).wrapping_add(0_i64)) != 0_i64) { 374 } else { 376 });
        }
        374 => {
            let _ = ((((l.v1276 as i64).wrapping_add(0_i64)).wrapping_neg()).wrapping_neg());
            l.v326 = (l.v1269.wrapping_add((l.v9.wrapping_add(79_i64))));
            return Some(351);
        }
        375 => {
            return Some(376);
        }
        376 => {
            return Some(378);
        }
        377 => {
            return Some(351);
        }
        378 => {
            let _ = ((l.ptr.wrapping_add(2_i64)), l.v1269);
            let _ = (((l.ptr.wrapping_add(3_i64)).wrapping_add(0_i64)), l.v9);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 15_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v320);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 15_i64);
            l.v335 = 0_i64;
            l.v334 = 3_i64;
            l.v8 = (l.size.wrapping_add(0_i64));
            return Some(380);
        }
        379 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 15_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v320);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 15_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), 0_i64);
            l.v334 = 4_i64;
            l.v335 = 0_i64;
            return Some(380);
        }
        380 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(l.v334)), l.v335);
            let _ = sub_eaf5da(&[0_i64, 0_i64, 0_i64]);
            l.v333 = ((l.v1233 as i64) as u8);
            return Some(381);
        }
        381 => {
            return Some(if (l.v8 != 0_i64) { 382 } else { 414 });
        }
        382 => {
            l.v336 = malloc(&[0_i64]);
            return Some(if (l.v336 == 0_i64) { 383 } else { 385 });
        }
        383 => {
            return Some(3261);
        }
        384 => {
            return Some(385);
        }
        385 => {
            l.v8 = l.v336;
            let _ = (l.v336, 7881694482296693090_i64);
            let _ = ((l.v336.wrapping_add(8_i64)), 101_i64);
            l.v6 = (l.size.wrapping_add(0_i64));
            l.v337 = sub_308640(&[(0_i64.wrapping_add(0_i64)), 0_i64]);
            return Some(if (l.v337 == 0_i64) { 386 } else { 388 });
        }
        386 => {
            return Some(3028);
        }
        387 => {
            return Some(388);
        }
        388 => {
            l.v11 = l.v337;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            let _ = ((((l.v1278.wrapping_add(0_i64)) as u8) as i64), 3_i64);
            let _ = ((l.v1278.wrapping_add(1_i64)), l.v6);
            let _ = ((l.v1278.wrapping_add(2_i64)), l.v11);
            let _ = ((l.v1278.wrapping_add(3_i64)), l.v6);
            l.v338 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 389 } else { 412 });
        }
        389 => {
            l.v1269 = (0_i64.wrapping_add(1_i64));
            return Some(390);
        }
        390 => {
            return Some(if (2_i64 != 0_i64) { 391 } else { 411 });
        }
        391 => {
            l.v339 = (l.v338.wrapping_add(360_i64));
            let _ = (((l.v1276 as i64).wrapping_add(0_i64)), l.v338);
            let _ = ((l.v1284.wrapping_add(0_i64)), (l.v338.wrapping_add(626_i64)));
            l.v6 = (3_i64.wrapping_mul((8_i64.wrapping_mul((((l.v1284.wrapping_add(0_i64)) as u32) as i64)))));
            l.v9 = -1_i64;
            return Some(392);
        }
        392 => {
            return Some(if (l.v6 == 0_i64) { 393 } else { 395 });
        }
        393 => {
            l.v9 = (l.v1284.wrapping_add(0_i64));
            return Some(406);
        }
        394 => {
            return Some(395);
        }
        395 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v11 = (l.v339.wrapping_add(24_i64));
            l.v340 = ((l.v339.wrapping_add(16_i64)) as u64);
            l.v341 = (((l.v340 as i64).wrapping_sub(9_i64)) as u64);
            return Some(if ((l.v340 as i64) >= 9_i64) { 396 } else { 397 });
        }
        396 => {
            l.v340 = (9_i64 as u64);
            return Some(397);
        }
        397 => {
            l.v7 = ((l.v341 as i64).wrapping_neg());
            l.v342 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v339.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v342 as i64) != 0_i64) { 398 } else { 399 });
        }
        398 => {
            l.v7 = (l.v342 as i64);
            return Some(399);
        }
        399 => {
            l.v343 = (((if (l.v7 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v7 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v9 = (l.v9 as i64).wrapping_add(1_i64) as i64;
            l.v6 = (l.v6 as i64).wrapping_sub(24_i64);
            l.v339 = l.v11;
            return Some(if ((l.v343 as i64) == 1_i64) { 392 } else { 400 });
        }
        _ => None,
    }
}

// split-helper 11/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part10(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a53 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab653 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaf5da = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            return Some(if ((l.v343 as i64) == 0_i64) { 401 } else { 405 });
        }
        401 => {
            l.v6 = ((l.v1276 as i64).wrapping_add(0_i64));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), ((l.v1276 as i64).wrapping_add(0_i64)));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v1269);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v9);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            l.v9 = (l.v9 as i64).wrapping_mul(32_i64);
            l.v344 = ((l.v6.wrapping_add(l.v9)) as i128);
            let _ = ((l.s2.wrapping_add(16_i64)), (l.v6.wrapping_add((l.v9.wrapping_add(16_i64)))));
            let _ = (l.s2, (l.v344 as i64));
            let _ = qmemcpy(&[(l.v6.wrapping_add(l.v9)), l.v1278, 32_i64]);
            l.v333 = ((l.v1233 as i64) as u8);
            return Some(if ((l.s2.wrapping_add(0_i64)) != 255_i64) { 402 } else { 403 });
        }
        402 => {
            let _ = sub_cd6a26(&[0_i64]);
            return Some(403);
        }
        403 => {
            return Some(415);
        }
        404 => {
            return Some(405);
        }
        405 => {
            return Some(406);
        }
        406 => {
            return Some(if (l.v1269 != 0_i64) { 407 } else { 409 });
        }
        407 => {
            l.v1269 = (l.v1269.wrapping_sub(1_i64));
            l.v338 = (((l.v1276 as i64).wrapping_add(0_i64)).wrapping_add(((8_i64.wrapping_mul(l.v9)).wrapping_add(632_i64))));
            return Some(390);
        }
        408 => {
            return Some(409);
        }
        409 => {
            return Some(411);
        }
        410 => {
            return Some(390);
        }
        411 => {
            let _ = ((l.ptr.wrapping_add(2_i64)), ((l.v1276 as i64).wrapping_add(0_i64)));
            let _ = (((l.ptr.wrapping_add(3_i64)).wrapping_add(0_i64)), l.v9);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 9_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v8);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 9_i64);
            l.v346 = 0_i64;
            l.v345 = 3_i64;
            l.v333 = ((l.v1233 as i64) as u8);
            return Some(413);
        }
        412 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 9_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v8);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 9_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), 0_i64);
            l.v345 = 4_i64;
            l.v346 = 0_i64;
            return Some(413);
        }
        413 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(l.v345)), l.v346);
            let _ = sub_eaf5da(&[0_i64, 0_i64, 0_i64]);
            return Some(414);
        }
        414 => {
            return Some(415);
        }
        415 => {
            l.v347 = malloc(&[0_i64]);
            return Some(if (l.v347 == 0_i64) { 416 } else { 418 });
        }
        416 => {
            return Some(3025);
        }
        417 => {
            return Some(418);
        }
        418 => {
            l.v8 = l.v347;
            let _ = qmemcpy(&[l.v347, ("match_rank".as_ptr() as i64), 10_i64]);
            l.v348 = malloc(&[0_i64]);
            return Some(if (l.v348 == 0_i64) { 419 } else { 421 });
        }
        419 => {
            return Some(3025);
        }
        420 => {
            return Some(421);
        }
        421 => {
            let _ = qmemcpy(&[l.v348, ("non-ranked".as_ptr() as i64), 10_i64]);
            let _ = ((((l.v1278.wrapping_add(0_i64)) as u8) as i64), 3_i64);
            let _ = ((l.v1278.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v1278.wrapping_add(2_i64)), l.v348);
            let _ = ((l.v1278.wrapping_add(3_i64)), (0_i64.wrapping_add(1_i64)));
            l.v349 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 422 } else { 451 });
        }
        422 => {
            l.v1269 = (0_i64.wrapping_add(1_i64));
            return Some(423);
        }
        423 => {
            return Some(if (2_i64 != 0_i64) { 424 } else { 450 });
        }
        424 => {
            l.v350 = (l.v349.wrapping_add(360_i64));
            let _ = (((l.v1276 as i64).wrapping_add(0_i64)), l.v349);
            let _ = ((l.v1284.wrapping_add(0_i64)), (l.v349.wrapping_add(626_i64)));
            l.v6 = (3_i64.wrapping_mul((8_i64.wrapping_mul((((l.v1284.wrapping_add(0_i64)) as u32) as i64)))));
            l.v9 = -1_i64;
            return Some(425);
        }
        425 => {
            return Some(if (l.v6 == 0_i64) { 426 } else { 428 });
        }
        426 => {
            l.v9 = (l.v1284.wrapping_add(0_i64));
            return Some(445);
        }
        427 => {
            return Some(428);
        }
        428 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v11 = (l.v350.wrapping_add(24_i64));
            l.v351 = ((l.v350.wrapping_add(16_i64)) as u64);
            l.v352 = (((l.v351 as i64).wrapping_sub(10_i64)) as u64);
            return Some(if ((l.v351 as i64) >= 10_i64) { 429 } else { 430 });
        }
        429 => {
            l.v351 = (10_i64 as u64);
            return Some(430);
        }
        430 => {
            l.v7 = ((l.v352 as i64).wrapping_neg());
            l.v353 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v350.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v353 as i64) != 0_i64) { 431 } else { 432 });
        }
        431 => {
            l.v7 = (l.v353 as i64);
            return Some(432);
        }
        432 => {
            l.v354 = (((if (l.v7 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v7 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v9 = (l.v9 as i64).wrapping_add(1_i64) as i64;
            l.v6 = (l.v6 as i64).wrapping_sub(24_i64);
            l.v350 = l.v11;
            return Some(if ((l.v354 as i64) == 1_i64) { 425 } else { 433 });
        }
        433 => {
            return Some(if ((l.v354 as i64) == 0_i64) { 434 } else { 444 });
        }
        434 => {
            l.v6 = ((l.v1276 as i64).wrapping_add(0_i64));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), ((l.v1276 as i64).wrapping_add(0_i64)));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v1269);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v9);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            l.v9 = (l.v9 as i64).wrapping_mul(32_i64);
            l.v355 = ((l.v6.wrapping_add(l.v9)) as i128);
            let _ = ((l.s2.wrapping_add(16_i64)), (l.v6.wrapping_add((l.v9.wrapping_add(16_i64)))));
            let _ = (l.s2, (l.v355 as i64));
            let _ = qmemcpy(&[(l.v6.wrapping_add(l.v9)), l.v1278, 32_i64]);
            l.v333 = ((l.v1233 as i64) as u8);
            return Some(if (((l.s2.wrapping_add(0_i64)) != 255_i64) && ((l.s2.wrapping_add(0_i64)) >= 3_i64)) { 435 } else { 442 });
        }
        435 => {
            return Some(if ((l.s2.wrapping_add(0_i64)) == 3_i64) { 436 } else { 437 });
        }
        436 => {
            let _ = sub_3f795d(&[(0_i64.wrapping_add(8_i64)), (0_i64.wrapping_add(16_i64))]);
            return Some(441);
        }
        437 => {
            return Some(if ((l.s2.wrapping_add(0_i64)) == 4_i64) { 438 } else { 439 });
        }
        438 => {
            let _ = sub_cd6a53(&[(0_i64.wrapping_add(8_i64))]);
            return Some(440);
        }
        439 => {
            let _ = sub_eab653(&[(0_i64.wrapping_add(8_i64))]);
            return Some(440);
        }
        _ => None,
    }
}

// split-helper 12/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part11(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a53 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab653 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaf5da = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            return Some(441);
        }
        441 => {
            return Some(442);
        }
        442 => {
            return Some(453);
        }
        443 => {
            return Some(444);
        }
        444 => {
            return Some(445);
        }
        445 => {
            return Some(if (l.v1269 != 0_i64) { 446 } else { 448 });
        }
        446 => {
            l.v1269 = (l.v1269.wrapping_sub(1_i64));
            l.v349 = (((l.v1276 as i64).wrapping_add(0_i64)).wrapping_add(((8_i64.wrapping_mul(l.v9)).wrapping_add(632_i64))));
            return Some(423);
        }
        447 => {
            return Some(448);
        }
        448 => {
            return Some(450);
        }
        449 => {
            return Some(423);
        }
        450 => {
            let _ = ((l.ptr.wrapping_add(2_i64)), ((l.v1276 as i64).wrapping_add(0_i64)));
            let _ = (((l.ptr.wrapping_add(3_i64)).wrapping_add(0_i64)), l.v9);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 10_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v8);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 10_i64);
            l.v357 = 0_i64;
            l.v356 = 3_i64;
            l.v333 = ((l.v1233 as i64) as u8);
            return Some(452);
        }
        451 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 10_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v8);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 10_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), 0_i64);
            l.v356 = 4_i64;
            l.v357 = 0_i64;
            return Some(452);
        }
        452 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(l.v356)), l.v357);
            let _ = sub_eaf5da(&[0_i64, 0_i64, 0_i64]);
            return Some(453);
        }
        453 => {
            l.v358 = malloc(&[0_i64]);
            return Some(if (l.v358 == 0_i64) { 454 } else { 456 });
        }
        454 => {
            return Some(2103);
        }
        455 => {
            return Some(456);
        }
        456 => {
            l.v8 = l.v358;
            let _ = (l.v358, 1701080941_i64);
            l.v11 = ((3_i64.wrapping_mul((l.v333 as i64))).wrapping_add(6_i64));
            l.v359 = malloc(&[0_i64]);
            return Some(if (l.v359 == 0_i64) { 457 } else { 459 });
        }
        457 => {
            return Some(3027);
        }
        458 => {
            return Some(459);
        }
        459 => {
            l.v360 = l.v359;
            l.v361 = 0_i64;
            return Some(if ((l.v333 as i64) != 0_i64) { 460 } else { 461 });
        }
        460 => {
            l.v361 = 0_i64;
            return Some(461);
        }
        461 => {
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            let _ = ((((l.v1278.wrapping_add(0_i64)) as u8) as i64), 3_i64);
            let _ = ((l.v1278.wrapping_add(1_i64)), ((3_i64.wrapping_mul((l.v333 as i64))).wrapping_add(6_i64)));
            let _ = ((l.v1278.wrapping_add(2_i64)), l.v360);
            let _ = ((l.v1278.wrapping_add(3_i64)), (l.v1278.wrapping_add(1_i64)));
            l.v362 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 462 } else { 491 });
        }
        462 => {
            l.v1269 = (0_i64.wrapping_add(1_i64));
            return Some(463);
        }
        463 => {
            return Some(if (2_i64 != 0_i64) { 464 } else { 490 });
        }
        464 => {
            l.v363 = (l.v362.wrapping_add(360_i64));
            let _ = (((l.v1276 as i64).wrapping_add(0_i64)), l.v362);
            l.v1234 = (l.v362.wrapping_add(626_i64));
            l.v364 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v1234))));
            l.v365 = -1_i64;
            return Some(465);
        }
        465 => {
            return Some(if (l.v364 == 0_i64) { 466 } else { 468 });
        }
        466 => {
            l.v365 = l.v1234;
            return Some(485);
        }
        467 => {
            return Some(468);
        }
        468 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v366 = (l.v363.wrapping_add(24_i64));
            l.v367 = ((l.v363.wrapping_add(16_i64)) as u64);
            l.v368 = (((l.v367 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v367 as i64) >= 4_i64) { 469 } else { 470 });
        }
        469 => {
            l.v367 = (4_i64 as u64);
            return Some(470);
        }
        470 => {
            l.v369 = ((l.v368 as i64).wrapping_neg());
            l.v370 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v363.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v370 as i64) != 0_i64) { 471 } else { 472 });
        }
        471 => {
            l.v369 = (l.v370 as i64);
            return Some(472);
        }
        472 => {
            l.v371 = (((if (l.v369 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v369 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v365 = (l.v365 as i64).wrapping_add(1_i64) as i64;
            l.v364 = (l.v364 as i64).wrapping_sub(24_i64);
            l.v363 = l.v366;
            return Some(if ((l.v371 as i64) == 1_i64) { 465 } else { 473 });
        }
        473 => {
            return Some(if ((l.v371 as i64) == 0_i64) { 474 } else { 484 });
        }
        474 => {
            l.v372 = (((l.v1276 as i64).wrapping_add(0_i64)) as f64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), ((l.v1276 as i64).wrapping_add(0_i64)));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v1269);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v365);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            l.v373 = (32_i64.wrapping_mul(l.v365));
            l.v374 = (((l.v372 as i64).wrapping_add(l.v373)) as i128);
            let _ = ((l.s2.wrapping_add(16_i64)), ((l.v372 as i64).wrapping_add((l.v373.wrapping_add(16_i64)))));
            let _ = (l.s2, (l.v374 as i64));
            let _ = qmemcpy(&[((l.v372 as i64).wrapping_add(l.v373)), l.v1278, 32_i64]);
            l.v375 = (((l.v1275 as i64).wrapping_add(0_i64)) as u64);
            l.v376 = l.v1291;
            l.v377 = ((l.size.wrapping_add(0_i64)) as u64);
            return Some(if (((l.s2.wrapping_add(0_i64)) != 255_i64) && ((l.s2.wrapping_add(0_i64)) >= 3_i64)) { 475 } else { 482 });
        }
        475 => {
            return Some(if ((l.s2.wrapping_add(0_i64)) == 3_i64) { 476 } else { 477 });
        }
        476 => {
            let _ = sub_3f795d(&[(0_i64.wrapping_add(8_i64)), (0_i64.wrapping_add(16_i64))]);
            return Some(481);
        }
        477 => {
            return Some(if ((l.s2.wrapping_add(0_i64)) == 4_i64) { 478 } else { 479 });
        }
        478 => {
            let _ = sub_cd6a53(&[(0_i64.wrapping_add(8_i64))]);
            return Some(480);
        }
        479 => {
            let _ = sub_eab653(&[(0_i64.wrapping_add(8_i64))]);
            return Some(480);
        }
        _ => None,
    }
}

// split-helper 13/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part12(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68290 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a53 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab653 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaf5da = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            return Some(481);
        }
        481 => {
            return Some(482);
        }
        482 => {
            return Some(493);
        }
        483 => {
            return Some(484);
        }
        484 => {
            return Some(485);
        }
        485 => {
            return Some(if (l.v1269 != 0_i64) { 486 } else { 488 });
        }
        486 => {
            l.v1269 = (l.v1269.wrapping_sub(1_i64));
            l.v362 = (((l.v1276 as i64).wrapping_add(0_i64)).wrapping_add(((8_i64.wrapping_mul(l.v365)).wrapping_add(632_i64))));
            return Some(463);
        }
        487 => {
            return Some(488);
        }
        488 => {
            return Some(490);
        }
        489 => {
            return Some(463);
        }
        490 => {
            let _ = ((l.ptr.wrapping_add(2_i64)), ((l.v1276 as i64).wrapping_add(0_i64)));
            let _ = (((l.ptr.wrapping_add(3_i64)).wrapping_add(0_i64)), l.v365);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 4_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v8);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 4_i64);
            l.v379 = 0_i64;
            l.v378 = 3_i64;
            return Some(492);
        }
        491 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 4_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v8);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 4_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), 0_i64);
            l.v378 = 4_i64;
            l.v379 = 0_i64;
            return Some(492);
        }
        492 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(l.v378)), l.v379);
            let _ = sub_eaf5da(&[0_i64, 0_i64, 0_i64]);
            l.v375 = (((l.v1275 as i64).wrapping_add(0_i64)) as u64);
            l.v376 = l.v1291;
            l.v377 = ((l.size.wrapping_add(0_i64)) as u64);
            return Some(493);
        }
        493 => {
            l.v380 = (sub_b68290(&[]) as f64);
            let _ = (((l.v375 as i64).wrapping_add(23208_i64)), sub_1fa22b0(&[0_i64]));
            let _ = ((l.s2.wrapping_add(24_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.s2.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.s2.wrapping_add(0_i64)), 5_i64);
            l.v381 = ((l.v375 as i64).wrapping_add(25504_i64));
            l.v382 = ((l.v375 as i64).wrapping_add(25512_i64));
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 5_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), (l.s2.wrapping_add(1_i64)));
            let _ = ((((l.ptr.wrapping_add(0_i64)).wrapping_add(2_i64)).wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((((l.ptr.wrapping_add(0_i64)).wrapping_add(6_i64)).wrapping_add(1_i64)), ((0_i64.wrapping_add(1_i64)).wrapping_shr((8_i64 as u32))));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(15_i64)), (0_i64.wrapping_add(7_i64)));
            let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) });
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) >= 3_i64) { 494 } else { 501 });
        }
        494 => {
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == 3_i64) { 495 } else { 496 });
        }
        495 => {
            let _ = sub_3f795d(&[((0_i64.wrapping_add(0_i64)).wrapping_add(1_i64)), ((0_i64.wrapping_add(1_i64)).wrapping_add(0_i64))]);
            return Some(500);
        }
        496 => {
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == 4_i64) { 497 } else { 498 });
        }
        497 => {
            let _ = sub_cd6a53(&[((0_i64.wrapping_add(0_i64)).wrapping_add(1_i64))]);
            return Some(499);
        }
        498 => {
            let _ = sub_eab653(&[((0_i64.wrapping_add(0_i64)).wrapping_add(1_i64))]);
            return Some(499);
        }
        499 => {
            return Some(500);
        }
        500 => {
            return Some(501);
        }
        501 => {
            return Some(if ((l.v377 as i64) != 0_i64) { 502 } else { 503 });
        }
        502 => {
            let _ = free(&[0_i64]);
            return Some(503);
        }
        503 => {
            return Some(if ((l.v376.wrapping_sub(1_i64)) > -3_i64) { 504 } else { 506 });
        }
        504 => {
            return None;
        }
        505 => {
            return Some(506);
        }
        506 => {
            l.v54 = (l.v1290 as i64);
            return Some(507);
        }
        507 => {
            let _ = free(&[0_i64]);
            return None;
        }
        508 => {
            return Some(509);
        }
        509 => {
            l.v1290 = (1_i64 as u64);
            l.v9 = 0_i64;
            l.v6 = 0_i64;
            l.v296 = (((l.v1275 as i64).wrapping_add(0_i64)) as u64);
            l.v8 = (((l.v1275 as i64).wrapping_add(0_i64)).wrapping_add(25712_i64));
            return Some(if (l.v8 != 0_i64) { 510 } else { 512 });
        }
        510 => {
            return Some(282);
        }
        511 => {
            return Some(512);
        }
        512 => {
            return Some(513);
        }
        513 => {
            return Some(514);
        }
        514 => {
            l.v1289 = (0_i64.wrapping_add(1_i64));
            return Some(286);
        }
        515 => {
            return Some(516);
        }
        516 => {
            return Some(265);
        }
        517 => {
            return Some(518);
        }
        518 => {
            return Some(519);
        }
        519 => {
            l.v36 = (((l.a3.wrapping_add(8_i64)) ^ -9223372036854775808_i64) as u64);
            return Some(if ((l.v36 as i64) == 2_i64) { 520 } else { 524 });
        }
        _ => None,
    }
}

// split-helper 14/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part13(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_828e30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_833550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_872e20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b50400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70d20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b765a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v100 = ((l.a3.wrapping_add(24_i64)) as u64);
            return Some(if ((l.a3.wrapping_add(16_i64)) != 0_i64) { 521 } else { 523 });
        }
        521 => {
            let _ = (((l.a1 as i64).wrapping_add(57192_i64)), (l.v100 as i64));
            return None;
        }
        522 => {
            return Some(523);
        }
        523 => {
            l.v224 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v100 as i64), 0_i64]), 0_i64]) as i128);
            l.v37 = (((_mm_unpackhi_pd(&[(l.v224 as i64), (l.v224 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v224 as i64).wrapping_add(0_i64)))) as f64);
            return Some(531);
        }
        524 => {
            return Some(if ((l.v36 as i64) == 3_i64) { 525 } else { 527 });
        }
        525 => {
            let _ = (((l.a1 as i64).wrapping_add(57192_i64)), (l.a3.wrapping_add(16_i64)));
            return None;
        }
        526 => {
            return Some(527);
        }
        527 => {
            l.v37 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v36 as i64) == 4_i64) { 528 } else { 530 });
        }
        528 => {
            let _ = (((l.a1 as i64).wrapping_add(57192_i64)), (l.a3.wrapping_add(16_i64)));
            return None;
        }
        529 => {
            return Some(530);
        }
        530 => {
            return Some(531);
        }
        531 => {
            let _ = (((l.a1 as i64).wrapping_add(57192_i64)), (l.v37 as i64));
            return None;
        }
        532 => {
            return Some(533);
        }
        533 => {
            let _ = sub_872e20(&[(l.a1 as i64), (0_i64.wrapping_add(8_i64)), (0_i64.wrapping_add(48_i64))]);
            return None;
        }
        534 => {
            return Some(535);
        }
        535 => {
            let _ = ((l.size.wrapping_add(0_i64)), ((l.a4 as i64).wrapping_add(0_i64)));
            return Some(if ((sub_b50400(&[]) != 0_i64) && (((l.v11.wrapping_add(8_i64)) == -1_i64) && (((l.v11.wrapping_add(32_i64)) == 21_i64) && (bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v11.wrapping_add(24_i64))]); 0_i64 }), 0_i64, 0_i64]) == 0_i64)))) { 536 } else { 544 });
        }
        536 => {
            return Some(if (0_i64 >= 2_i64) { 537 } else { 542 });
        }
        537 => {
            let _ = (((l.ptr.wrapping_add(3_i64)).wrapping_add(0_i64)), 2_i64);
            let _ = (((l.ptr.wrapping_add(3_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v1266 as i64), 18_i64);
            let _ = ((l.v1267 as i64), 0_i64);
            let _ = (((l.v1267 as i64).wrapping_add(1_i64)), 73_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), 33670623_i64);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(1_i64)), 30_i64);
            let _ = (((l.v1266 as i64).wrapping_add(1_i64)), 21204253540353_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 538 } else { 539 });
        }
        538 => {
            let _ = (0_i64, 0_i64);
            return Some(539);
        }
        539 => {
            l.v236 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 540 } else { 541 });
        }
        540 => {
            l.v236 = 0_i64;
            return Some(541);
        }
        541 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [0_i64, 0_i64]); 0_i64 });
            return Some(542);
        }
        542 => {
            let _ = sub_b70d20(&[0_i64, 0_i64]);
            let _ = ((l.v12.wrapping_add(57403_i64)), 1_i64);
            let _ = ((l.v12.wrapping_add(54016_i64)), 0_i64);
            let _ = ((l.v12.wrapping_add(57184_i64)), (l.size.wrapping_add(((1500.0_f64).to_bits() as i64))));
            let _ = sub_828e30(&[0_i64]);
            return None;
        }
        543 => {
            return Some(544);
        }
        544 => {
            l.v59 = (l.v11.wrapping_add(88_i64));
            return Some(if ((l.v11.wrapping_add(48_i64)) == -9223372036854775808_i64) { 545 } else { 551 });
        }
        545 => {
            let _ = ((l.v1322.wrapping_add(0_i64)), -1_i64);
            l.v60 = (l.v11.wrapping_add(8_i64));
            return Some(if (l.v59 != -9223372036854775808_i64) { 546 } else { 550 });
        }
        546 => {
            return Some(547);
        }
        547 => {
            let _ = sub_b765a0(&[0_i64, 0_i64]);
            return Some(548);
        }
        548 => {
            let _ = sub_b765a0(&[0_i64, 0_i64]);
            let _ = sub_833550(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return None;
        }
        549 => {
            return Some(550);
        }
        550 => {
            return Some(555);
        }
        551 => {
            let _ = sub_b765a0(&[0_i64, (0_i64.wrapping_add(48_i64))]);
            l.v60 = (l.v11.wrapping_add(8_i64));
            return Some(if (l.v59 != -9223372036854775808_i64) { 552 } else { 554 });
        }
        552 => {
            return Some(547);
        }
        553 => {
            return Some(554);
        }
        554 => {
            return Some(555);
        }
        555 => {
            let _ = ((l.v1323.wrapping_add(0_i64)), -1_i64);
            return Some(548);
        }
        556 => {
            return Some(557);
        }
        557 => {
            l.v55 = (l.a3.wrapping_add(8_i64));
            l.v56 = (l.a3.wrapping_add(48_i64));
            l.v57 = (l.a3.wrapping_add(8_i64));
            l.v58 = (5_i64 as u64);
            return Some(if ((l.v57 ^ -9223372036854775808_i64) < 10_i64) { 558 } else { 559 });
        }
        558 => {
            l.v58 = (((l.a3.wrapping_add(8_i64)) ^ -9223372036854775808_i64) as u64);
            return Some(559);
        }
        559 => {
            let _ = ((l.size.wrapping_add(0_i64)), ((l.a4 as i64).wrapping_add(0_i64)));
            return Some(match (l.v58 as i64) {
                0_i64 => 561, /* unrecovered variant at 0x863ca0 */
                _ => 592, /* unrecovered default arm at 0x863ca0 */
            });
        }
        _ => None,
    }
}

// split-helper 15/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part14(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b765a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            return Some(561);
        }
        561 => {
            return Some(590);
        }
        562 => {
            return Some(563);
        }
        563 => {
            return Some(if ((l.a3.wrapping_add(16_i64)) == 0_i64) { 564 } else { 566 });
        }
        564 => {
            return Some(590);
        }
        565 => {
            return Some(566);
        }
        566 => {
            return Some(593);
        }
        567 => {
            return Some(568);
        }
        568 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v202 = ((l.a3.wrapping_add(24_i64)) as u64);
            return Some(if ((l.a3.wrapping_add(16_i64)) != 0_i64) { 569 } else { 570 });
        }
        569 => {
            l.v204 = ((l.v202 as i64) as f64);
            return Some(571);
        }
        570 => {
            l.v203 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v202 as i64), 0_i64]), 0_i64]) as i128);
            l.v204 = (((_mm_unpackhi_pd(&[(l.v203 as i64), (l.v203 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v203 as i64).wrapping_add(0_i64)))) as f64);
            return Some(571);
        }
        571 => {
            return Some(if ((l.v204 as i64) == ((0.0_f64).to_bits() as i64)) { 572 } else { 574 });
        }
        572 => {
            return Some(590);
        }
        573 => {
            return Some(574);
        }
        574 => {
            return Some(593);
        }
        575 => {
            return Some(576);
        }
        576 => {
            return Some(if ((l.a3.wrapping_add(16_i64)) == ((0.0_f64).to_bits() as i64)) { 577 } else { 579 });
        }
        577 => {
            return Some(590);
        }
        578 => {
            return Some(579);
        }
        579 => {
            return Some(593);
        }
        580 => {
            return Some(581);
        }
        581 => {
            return Some(if ((l.a3.wrapping_add(16_i64)) != ((0.0_f64).to_bits() as i64)) { 582 } else { 584 });
        }
        582 => {
            return Some(593);
        }
        583 => {
            return Some(584);
        }
        584 => {
            return Some(590);
        }
        585 => {
            return Some(586);
        }
        586 => {
            return Some(if ((l.v55.wrapping_add(((8_i64.wrapping_mul((if (l.v57 == -1_i64) { 1_i64 } else { 0_i64 }))).wrapping_add(16_i64)))) != 0_i64) { 587 } else { 589 });
        }
        587 => {
            return Some(593);
        }
        588 => {
            return Some(589);
        }
        589 => {
            return Some(590);
        }
        590 => {
            let _ = ((l.v1320.wrapping_add(0_i64)), -1_i64);
            return Some(595);
        }
        591 => {
            return Some(592);
        }
        592 => {
            return Some(593);
        }
        593 => {
            let _ = sub_b765a0(&[0_i64, 0_i64]);
            return Some(595);
        }
        594 => {
            return Some(595);
        }
        595 => {
            l.v197 = (l.v11.wrapping_add(88_i64));
            return Some(if (l.v56 == -9223372036854775808_i64) { 596 } else { 597 });
        }
        596 => {
            let _ = ((l.v1321.wrapping_add(0_i64)), -1_i64);
            return Some(598);
        }
        597 => {
            let _ = sub_b765a0(&[0_i64, (0_i64.wrapping_add(48_i64))]);
            return Some(598);
        }
        598 => {
            l.v198 = (l.size as f64);
            l.v199 = (5_i64 as u64);
            return Some(if ((l.v197 ^ -9223372036854775808_i64) < 10_i64) { 599 } else { 600 });
        }
        599 => {
            l.v199 = ((l.v197 ^ -9223372036854775808_i64) as u64);
            return Some(600);
        }
        _ => None,
    }
}

// split-helper 16/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part15(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7cca0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        600 => {
            return Some(match (l.v199 as i64) {
                0_i64 => 602, /* unrecovered variant at 0x863ca0 */
                _ => 633, /* unrecovered default arm at 0x863ca0 */
            });
        }
        601 => {
            return Some(602);
        }
        602 => {
            return Some(631);
        }
        603 => {
            return Some(604);
        }
        604 => {
            return Some(if ((l.v11.wrapping_add(96_i64)) == 0_i64) { 605 } else { 607 });
        }
        605 => {
            return Some(631);
        }
        606 => {
            return Some(607);
        }
        607 => {
            return Some(634);
        }
        608 => {
            return Some(609);
        }
        609 => {
            l.v205 = ((l.v11.wrapping_add(104_i64)) as u64);
            return Some(if ((l.v11.wrapping_add(96_i64)) != 0_i64) { 610 } else { 611 });
        }
        610 => {
            l.v207 = ((l.v205 as i64) as f64);
            return Some(612);
        }
        611 => {
            l.v206 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v205 as i64), 0_i64]), 0_i64]) as i128);
            l.v207 = (((_mm_unpackhi_pd(&[(l.v206 as i64), (l.v206 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v206 as i64).wrapping_add(0_i64)))) as f64);
            return Some(612);
        }
        612 => {
            return Some(if ((l.v207 as i64) == ((0.0_f64).to_bits() as i64)) { 613 } else { 615 });
        }
        613 => {
            return Some(631);
        }
        614 => {
            return Some(615);
        }
        615 => {
            return Some(634);
        }
        616 => {
            return Some(617);
        }
        617 => {
            return Some(if ((l.v11.wrapping_add(96_i64)) == ((0.0_f64).to_bits() as i64)) { 618 } else { 620 });
        }
        618 => {
            return Some(631);
        }
        619 => {
            return Some(620);
        }
        620 => {
            return Some(634);
        }
        621 => {
            return Some(622);
        }
        622 => {
            return Some(if ((l.v11.wrapping_add(96_i64)) != ((0.0_f64).to_bits() as i64)) { 623 } else { 625 });
        }
        623 => {
            return Some(634);
        }
        624 => {
            return Some(625);
        }
        625 => {
            return Some(631);
        }
        626 => {
            return Some(627);
        }
        627 => {
            return Some(if ((l.v197.wrapping_add(((if (l.v197 == -1_i64) { 1_i64 } else { 0_i64 }).wrapping_add(2_i64)))) != 0_i64) { 628 } else { 630 });
        }
        628 => {
            return Some(634);
        }
        629 => {
            return Some(630);
        }
        630 => {
            return Some(631);
        }
        631 => {
            let _ = ((l.v1317.wrapping_add(0_i64)), -2_i64);
            return Some(716);
        }
        632 => {
            return Some(633);
        }
        633 => {
            return Some(634);
        }
        634 => {
            l.v200 = sub_b7cca0(&[(0_i64.wrapping_add(88_i64)), 0_i64, 0_i64]);
            return Some(if (l.v200 != 0_i64) { 635 } else { 672 });
        }
        635 => {
            l.v201 = (5_i64 as u64);
            return Some(if ((l.v200 ^ -9223372036854775808_i64) < 10_i64) { 636 } else { 637 });
        }
        636 => {
            l.v201 = ((l.v200 ^ -9223372036854775808_i64) as u64);
            return Some(637);
        }
        637 => {
            return Some(match (l.v201 as i64) {
                0_i64 => 639, /* unrecovered variant at 0x863ca0 */
                _ => 669, /* unrecovered default arm at 0x863ca0 */
            });
        }
        638 => {
            return Some(639);
        }
        639 => {
            return Some(673);
        }
        _ => None,
    }
}

// split-helper 17/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part16(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b765a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7cca0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        640 => {
            return Some(641);
        }
        641 => {
            return Some(if ((l.v200.wrapping_add(8_i64)) == 0_i64) { 642 } else { 644 });
        }
        642 => {
            return Some(673);
        }
        643 => {
            return Some(644);
        }
        644 => {
            return Some(671);
        }
        645 => {
            return Some(646);
        }
        646 => {
            l.v541 = ((l.v200.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v200.wrapping_add(8_i64)) != 0_i64) { 647 } else { 648 });
        }
        647 => {
            l.v543 = ((l.v541 as i64) as f64);
            return Some(649);
        }
        648 => {
            l.v542 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v541 as i64), 0_i64]), 0_i64]) as i128);
            l.v543 = (((_mm_unpackhi_pd(&[(l.v542 as i64), (l.v542 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v542 as i64).wrapping_add(0_i64)))) as f64);
            return Some(649);
        }
        649 => {
            return Some(if ((l.v543 as i64) == ((0.0_f64).to_bits() as i64)) { 650 } else { 652 });
        }
        650 => {
            return Some(673);
        }
        651 => {
            return Some(652);
        }
        652 => {
            return Some(671);
        }
        653 => {
            return Some(654);
        }
        654 => {
            return Some(if ((l.v200.wrapping_add(8_i64)) == ((0.0_f64).to_bits() as i64)) { 655 } else { 657 });
        }
        655 => {
            return Some(673);
        }
        656 => {
            return Some(657);
        }
        657 => {
            return Some(671);
        }
        658 => {
            return Some(659);
        }
        659 => {
            return Some(if ((l.v200.wrapping_add(8_i64)) == ((0.0_f64).to_bits() as i64)) { 660 } else { 662 });
        }
        660 => {
            return Some(673);
        }
        661 => {
            return Some(662);
        }
        662 => {
            return Some(671);
        }
        663 => {
            return Some(664);
        }
        664 => {
            return Some(if ((l.v200.wrapping_add(((8_i64.wrapping_mul((if (l.v200 == -1_i64) { 1_i64 } else { 0_i64 }))).wrapping_add(16_i64)))) == 0_i64) { 665 } else { 667 });
        }
        665 => {
            return Some(673);
        }
        666 => {
            return Some(667);
        }
        667 => {
            return Some(671);
        }
        668 => {
            return Some(669);
        }
        669 => {
            return Some(671);
        }
        670 => {
            return Some(671);
        }
        671 => {
            let _ = sub_b765a0(&[0_i64, 0_i64]);
            return Some(674);
        }
        672 => {
            return Some(673);
        }
        673 => {
            let _ = (l.s2, -1_i64);
            return Some(674);
        }
        674 => {
            l.v533 = sub_b7cca0(&[(0_i64.wrapping_add(88_i64)), 0_i64, 0_i64]);
            return Some(if (l.v533 != 0_i64) { 675 } else { 712 });
        }
        675 => {
            l.v534 = (5_i64 as u64);
            return Some(if ((l.v533 ^ -9223372036854775808_i64) < 10_i64) { 676 } else { 677 });
        }
        676 => {
            l.v534 = ((l.v533 ^ -9223372036854775808_i64) as u64);
            return Some(677);
        }
        677 => {
            return Some(match (l.v534 as i64) {
                0_i64 => 679, /* unrecovered variant at 0x863ca0 */
                _ => 709, /* unrecovered default arm at 0x863ca0 */
            });
        }
        678 => {
            return Some(679);
        }
        679 => {
            return Some(713);
        }
        _ => None,
    }
}

// split-helper 18/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part17(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b765a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        680 => {
            return Some(681);
        }
        681 => {
            return Some(if ((l.v533.wrapping_add(8_i64)) == 0_i64) { 682 } else { 684 });
        }
        682 => {
            return Some(713);
        }
        683 => {
            return Some(684);
        }
        684 => {
            return Some(711);
        }
        685 => {
            return Some(686);
        }
        686 => {
            l.v544 = ((l.v533.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v533.wrapping_add(8_i64)) != 0_i64) { 687 } else { 688 });
        }
        687 => {
            l.v546 = ((l.v544 as i64) as f64);
            return Some(689);
        }
        688 => {
            l.v545 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v544 as i64), 0_i64]), 0_i64]) as i128);
            l.v546 = (((_mm_unpackhi_pd(&[(l.v545 as i64), (l.v545 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v545 as i64).wrapping_add(0_i64)))) as f64);
            return Some(689);
        }
        689 => {
            return Some(if ((l.v546 as i64) == ((0.0_f64).to_bits() as i64)) { 690 } else { 692 });
        }
        690 => {
            return Some(713);
        }
        691 => {
            return Some(692);
        }
        692 => {
            return Some(711);
        }
        693 => {
            return Some(694);
        }
        694 => {
            return Some(if ((l.v533.wrapping_add(8_i64)) == ((0.0_f64).to_bits() as i64)) { 695 } else { 697 });
        }
        695 => {
            return Some(713);
        }
        696 => {
            return Some(697);
        }
        697 => {
            return Some(711);
        }
        698 => {
            return Some(699);
        }
        699 => {
            return Some(if ((l.v533.wrapping_add(8_i64)) == ((0.0_f64).to_bits() as i64)) { 700 } else { 702 });
        }
        700 => {
            return Some(713);
        }
        701 => {
            return Some(702);
        }
        702 => {
            return Some(711);
        }
        703 => {
            return Some(704);
        }
        704 => {
            return Some(if ((l.v533.wrapping_add(((8_i64.wrapping_mul((if (l.v533 == -1_i64) { 1_i64 } else { 0_i64 }))).wrapping_add(16_i64)))) == 0_i64) { 705 } else { 707 });
        }
        705 => {
            return Some(713);
        }
        706 => {
            return Some(707);
        }
        707 => {
            return Some(711);
        }
        708 => {
            return Some(709);
        }
        709 => {
            return Some(711);
        }
        710 => {
            return Some(711);
        }
        711 => {
            let _ = sub_b765a0(&[0_i64, 0_i64]);
            return Some(714);
        }
        712 => {
            return Some(713);
        }
        713 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), -1_i64);
            return Some(714);
        }
        714 => {
            let _ = qmemcpy(&[l.v1317, l.s2, 24_i64]);
            let _ = qmemcpy(&[(l.v1317.wrapping_add(3_i64)), l.ptr, 24_i64]);
            l.v198 = (l.size as f64);
            return Some(716);
        }
        715 => {
            return Some(716);
        }
        716 => {
            l.v535 = (l.v11.wrapping_add(128_i64));
            l.v536 = (5_i64 as u64);
            return Some(if ((l.v535 ^ -9223372036854775808_i64) < 10_i64) { 717 } else { 718 });
        }
        717 => {
            l.v536 = ((l.v535 ^ -9223372036854775808_i64) as u64);
            return Some(718);
        }
        718 => {
            return Some(match (l.v536 as i64) {
                0_i64 => 720, /* unrecovered variant at 0x863ca0 */
                _ => 743, /* unrecovered default arm at 0x863ca0 */
            });
        }
        719 => {
            return Some(720);
        }
        _ => None,
    }
}

// split-helper 19/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part18(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_874cd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        720 => {
            return Some(736);
        }
        721 => {
            return Some(722);
        }
        722 => {
            l.v537 = ((l.v11.wrapping_add(136_i64)) as u8);
            return Some(745);
        }
        723 => {
            return Some(724);
        }
        724 => {
            l.v538 = ((l.v11.wrapping_add(144_i64)) as u64);
            return Some(if ((l.v11.wrapping_add(136_i64)) != 0_i64) { 725 } else { 726 });
        }
        725 => {
            l.v540 = ((l.v538 as i64) as f64);
            return Some(727);
        }
        726 => {
            l.v539 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v538 as i64), 0_i64]), 0_i64]) as i128);
            l.v540 = (((_mm_unpackhi_pd(&[(l.v539 as i64), (l.v539 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v539 as i64).wrapping_add(0_i64)))) as f64);
            return Some(727);
        }
        727 => {
            l.v537 = ((if ((l.v540 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as u8);
            return Some(745);
        }
        728 => {
            return Some(729);
        }
        729 => {
            return Some(if ((l.v11.wrapping_add(136_i64)) != ((0.0_f64).to_bits() as i64)) { 730 } else { 732 });
        }
        730 => {
            return Some(738);
        }
        731 => {
            return Some(732);
        }
        732 => {
            return Some(736);
        }
        733 => {
            return Some(734);
        }
        734 => {
            return Some(if ((l.v11.wrapping_add(136_i64)) == ((0.0_f64).to_bits() as i64)) { 735 } else { 737 });
        }
        735 => {
            return Some(736);
        }
        736 => {
            l.v537 = (0_i64 as u8);
            return Some(739);
        }
        737 => {
            return Some(738);
        }
        738 => {
            l.v537 = (1_i64 as u8);
            return Some(739);
        }
        739 => {
            return Some(745);
        }
        740 => {
            return Some(741);
        }
        741 => {
            l.v537 = ((if ((l.v11.wrapping_add(((8_i64.wrapping_mul((if (l.v535 == -1_i64) { 1_i64 } else { 0_i64 }))).wrapping_add(144_i64)))) != 0_i64) { 1_i64 } else { 0_i64 }) as u8);
            return Some(745);
        }
        742 => {
            return Some(743);
        }
        743 => {
            l.v537 = (1_i64 as u8);
            return Some(745);
        }
        744 => {
            return Some(745);
        }
        745 => {
            let _ = sub_874cd0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return None;
        }
        746 => {
            return Some(747);
        }
        747 => {
            l.v19 = (l.a3.wrapping_add(8_i64));
            return Some(if (l.v19 == 0_i64) { 748 } else { 750 });
        }
        748 => {
            return None;
        }
        749 => {
            return Some(750);
        }
        750 => {
            return Some(if (((l.a1 as i64).wrapping_add(42672_i64)) == 1_i64) { 751 } else { 758 });
        }
        751 => {
            l.a2 = ((l.a1 as i64).wrapping_add(42656_i64));
            l.a3 = (4616_i64.wrapping_mul(((l.a1 as i64).wrapping_add(42664_i64))));
            return Some(752);
        }
        752 => {
            return Some(if (l.a3 != 0_i64) { 753 } else { 757 });
        }
        753 => {
            l.a3 = (l.a3 as i64).wrapping_sub(4616_i64);
            l.v120 = ((if ((l.a2.wrapping_add(4528_i64)) == ((l.a1 as i64).wrapping_add(42676_i64))) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.a2 = (l.a2 as i64).wrapping_add(4616_i64);
            return Some(if ((l.v120 as i64) != 0_i64) { 754 } else { 756 });
        }
        754 => {
            return Some(762);
        }
        755 => {
            return Some(756);
        }
        756 => {
            return Some(752);
        }
        757 => {
            return Some(758);
        }
        758 => {
            return Some(if (((l.a1 as i64).wrapping_add(85273_i64)) != 0_i64) { 759 } else { 761 });
        }
        759 => {
            return None;
        }
        _ => None,
    }
}

// split-helper 20/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=760..800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part19(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a32f50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4a440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a65300 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b765a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f31dc6 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        760 => {
            return Some(761);
        }
        761 => {
            return Some(762);
        }
        762 => {
            l.v84 = ((l.v19.wrapping_add(120_i64)) as f64);
            return Some(if ((l.v84 as i64) != ((0.0_f64).to_bits() as i64)) { 763 } else { 764 });
        }
        763 => {
            let _ = (((l.a1 as i64).wrapping_add(57208_i64)), (l.v84 as i64));
            let _ = sub_f31dc6(&[(0_i64.wrapping_add(19888_i64)), l.a2, l.a3, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v19.wrapping_add(120_i64))]); 0_i64 })]);
            return Some(764);
        }
        764 => {
            return None;
        }
        765 => {
            return Some(766);
        }
        766 => {
            l.v7 = -9223372036854775808_i64;
            l.v29 = (((l.a3.wrapping_add(168_i64)) ^ -9223372036854775808_i64) as u64);
            return Some(match (l.v29 as i64) {
                0_i64 => 768, /* unrecovered variant at 0x863ca0 */
                _ => 777, /* unrecovered default arm at 0x863ca0 */
            });
        }
        767 => {
            return Some(768);
        }
        768 => {
            l.a6 = ((l.a3.wrapping_add(176_i64)) as i128);
            return Some(779);
        }
        769 => {
            return Some(770);
        }
        770 => {
            let _ = ((l.a6 as i64), (l.a3.wrapping_add(176_i64)));
            return Some(779);
        }
        771 => {
            return Some(772);
        }
        772 => {
            l.v30 = ((l.a3.wrapping_add(184_i64)) as u64);
            return Some(if ((l.a3.wrapping_add(176_i64)) != 0_i64) { 773 } else { 774 });
        }
        773 => {
            let _ = ((l.a6 as i64), (l.v30 as i64));
            return Some(775);
        }
        774 => {
            l.v211 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v30 as i64), 0_i64]), 0_i64]) as i128);
            l.a6 = (_mm_unpackhi_pd(&[(l.v211 as i64), (l.v211 as i64)]) as i128);
            let _ = ((l.a6 as i64), ((l.a6 as i64).wrapping_add(((l.v211 as i64).wrapping_add(0_i64)))));
            return Some(775);
        }
        775 => {
            return Some(779);
        }
        776 => {
            return Some(777);
        }
        777 => {
            l.a6 = (0_i64 as i128);
            return Some(779);
        }
        778 => {
            return Some(779);
        }
        779 => {
            return Some(if ((0_i64.wrapping_add((l.a1 as i64))) == -1_i64) { 780 } else { 781 });
        }
        780 => {
            l.v212 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(782);
        }
        781 => {
            l.v212 = (((l.a1 as i64).wrapping_add(84996_i64)) as f64);
            return Some(782);
        }
        782 => {
            return Some(if (((l.a6 as i64).wrapping_mul((l.v212 as i64))) <= ((0.0_f64).to_bits() as i64)) { 783 } else { 785 });
        }
        783 => {
            return None;
        }
        784 => {
            return Some(785);
        }
        785 => {
            let _ = (((l.v1276 as i64).wrapping_add(0_i64)), (l.v212 as i64));
            let _ = (l.size, (l.a6 as i64));
            let _ = sub_b765a0(&[0_i64, (0_i64.wrapping_add(48_i64))]);
            l.v213 = sub_a4a440(&[(0_i64.wrapping_add(26120_i64)), 0_i64, 0_i64]);
            return Some(if (l.v213 != 0_i64) { 786 } else { 794 });
        }
        786 => {
            l.v217 = (l.v213 as u64);
            l.v218 = ((l.v12.wrapping_add(26232_i64)) as u64);
            return Some(if (l.v213 >= (l.v218 as i64)) { 787 } else { 789 });
        }
        787 => {
            return Some(1073);
        }
        788 => {
            return Some(789);
        }
        789 => {
            return Some(if (sub_a32f50(&[(({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v12.wrapping_add(26224_i64))]); 0_i64 }).wrapping_add((32_i64.wrapping_mul((l.v217 as i64)))))]) != 0_i64) { 790 } else { 793 });
        }
        790 => {
            l.v219 = (l.v1305.wrapping_add(1_i64));
            let _ = sub_a65300(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64]);
            return Some(if ((l.v1305.wrapping_add(0_i64)) != 0_i64) { 791 } else { 792 });
        }
        791 => {
            let _ = free(&[0_i64]);
            return Some(792);
        }
        792 => {
            l.v1306 = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)) as u64);
            let _ = (l.v1305, (l.ptr.wrapping_add(0_i64)));
            return Some(793);
        }
        793 => {
            return Some(794);
        }
        794 => {
            l.v8 = (l.v11.wrapping_add(88_i64));
            return Some(if ((l.v12.wrapping_add(57440_i64)) == 2_i64) { 795 } else { 820 });
        }
        795 => {
            l.v220 = (((l.v11.wrapping_add(128_i64)) ^ -9223372036854775808_i64) as u64);
            return Some(if ((l.v220 as i64) == 2_i64) { 796 } else { 808 });
        }
        796 => {
            l.v520 = ((l.v11.wrapping_add(144_i64)) as u64);
            l.v221 = (l.size as f64);
            l.v222 = (((l.v1276 as i64).wrapping_add(0_i64)) as f64);
            return Some(if ((l.v11.wrapping_add(136_i64)) == 0_i64) { 797 } else { 807 });
        }
        797 => {
            l.v563 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v520 as i64), 0_i64]), 0_i64]) as i128);
            l.v223 = (((_mm_unpackhi_pd(&[(l.v563 as i64), (l.v563 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v563 as i64).wrapping_add(0_i64)))) as f64);
            return Some(798);
        }
        798 => {
            return Some(if ((l.v223 as i64) != (((l.v1275 as i64).wrapping_add(0_i64)).wrapping_add(57396_i64))) { 799 } else { 801 });
        }
        799 => {
            return Some(841);
        }
        _ => None,
    }
}

// split-helper 21/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=800..840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part20(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13cdfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62d220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62e590 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62e830 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        800 => {
            return Some(801);
        }
        801 => {
            return Some(802);
        }
        802 => {
            return Some(if ((l.v11.wrapping_add(8_i64)) != -1_i64) { 803 } else { 805 });
        }
        803 => {
            return Some(841);
        }
        804 => {
            return Some(805);
        }
        805 => {
            return Some(3048);
        }
        806 => {
            return Some(807);
        }
        807 => {
            l.v223 = ((l.v520 as i64) as f64);
            return Some(815);
        }
        808 => {
            l.v221 = (l.size as f64);
            l.v222 = (((l.v1276 as i64).wrapping_add(0_i64)) as f64);
            return Some(if ((l.v220 as i64) == 3_i64) { 809 } else { 810 });
        }
        809 => {
            l.v223 = ((l.v11.wrapping_add(136_i64)) as f64);
            return Some(814);
        }
        810 => {
            return Some(if ((l.v220 as i64) != 4_i64) { 811 } else { 813 });
        }
        811 => {
            return Some(841);
        }
        812 => {
            return Some(813);
        }
        813 => {
            l.v223 = ((l.v11.wrapping_add(136_i64)) as f64);
            return Some(814);
        }
        814 => {
            return Some(815);
        }
        815 => {
            return Some(if ((l.v223 as i64) == ((-1.0_f64).to_bits() as i64)) { 816 } else { 818 });
        }
        816 => {
            return Some(802);
        }
        817 => {
            return Some(818);
        }
        818 => {
            return Some(798);
        }
        819 => {
            return Some(820);
        }
        820 => {
            return Some(if ((l.v12.wrapping_add(70064_i64)) == 0_i64) { 821 } else { 823 });
        }
        821 => {
            return Some(841);
        }
        822 => {
            return Some(823);
        }
        823 => {
            l.v9 = (((l.v1275 as i64).wrapping_add(0_i64)).wrapping_add(70064_i64));
            let _ = sub_62e590(&[0_i64, ((0_i64.wrapping_add(0_i64)).wrapping_add(70064_i64)), 0_i64, 0_i64]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 824 } else { 826 });
        }
        824 => {
            let _ = sub_62d220(&[0_i64]);
            return Some(841);
        }
        825 => {
            return Some(826);
        }
        826 => {
            let _ = qmemcpy(&[l.v1278, ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 24_i64]);
            let _ = sub_62e590(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.s2.wrapping_add(0_i64)) != 255_i64) { 827 } else { 829 });
        }
        827 => {
            let _ = sub_62d220(&[0_i64]);
            let _ = sub_13cdfd0(&[0_i64]);
            l.v532 = (l.v1278.wrapping_add(0_i64));
            return Some(835);
        }
        828 => {
            return Some(829);
        }
        829 => {
            let _ = qmemcpy(&[l.v1312, (l.s2.wrapping_add(8_i64)), 24_i64]);
            let _ = sub_13cdfd0(&[0_i64]);
            l.v564 = (l.v1278.wrapping_add(0_i64));
            return Some(if ((l.v1278.wrapping_add(0_i64)) != -1_i64) { 830 } else { 833 });
        }
        830 => {
            l.v120 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v120 as i64) != 0_i64) { 831 } else { 832 });
        }
        831 => {
            let _ = free(&[0_i64]);
            return Some(832);
        }
        832 => {
            return Some(833);
        }
        833 => {
            let _ = sub_62e830(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 834 } else { 846 });
        }
        834 => {
            let _ = sub_62d220(&[0_i64]);
            let _ = sub_13cdfd0(&[0_i64]);
            l.v532 = (l.v1312.wrapping_add(0_i64));
            return Some(835);
        }
        835 => {
            return Some(if (l.v532 != -1_i64) { 836 } else { 840 });
        }
        836 => {
            l.v120 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v120 as i64) != 0_i64) { 837 } else { 839 });
        }
        837 => {
            return Some(838);
        }
        838 => {
            let _ = free(&[0_i64]);
            return Some(839);
        }
        839 => {
            return Some(840);
        }
        _ => None,
    }
}

// split-helper 22/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=840..880
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part21(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13d0980 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62e590 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_63e050 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6490f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_653b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_653b30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_653e60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_665ac0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_873560 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        840 => {
            return Some(841);
        }
        841 => {
            return Some(if ((l.v1305.wrapping_add(0_i64)) == 0_i64) { 842 } else { 844 });
        }
        842 => {
            return None;
        }
        843 => {
            return Some(844);
        }
        844 => {
            l.v54 = (l.v1305.wrapping_add(1_i64));
            return Some(507);
        }
        845 => {
            return Some(846);
        }
        846 => {
            l.v1115 = (((l.v1275 as i64).wrapping_add(0_i64)).wrapping_add(57440_i64));
            let _ = ((0_i64.wrapping_add(2_i64)), ((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)));
            let _ = (0_i64, (l.ptr.wrapping_add(8_i64)));
            let _ = sub_63e050(&[0_i64, ((0_i64.wrapping_add(0_i64)).wrapping_add(57440_i64)), (0_i64.wrapping_add(88_i64))]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 847 } else { 850 });
        }
        847 => {
            let _ = sub_653b30(&[0_i64]);
            let _ = sub_653b00(&[0_i64]);
            return Some(848);
        }
        848 => {
            let _ = sub_653b00(&[0_i64]);
            return Some(841);
        }
        849 => {
            return Some(850);
        }
        850 => {
            l.v1280 = ((l.ptr.wrapping_add(2_i64)).wrapping_add(1_i64));
            l.v1279 = (((l.ptr.wrapping_add(1_i64)).wrapping_add(8_i64)) as i128);
            let _ = ((l.v1278.wrapping_add(3_i64)), (l.ptr.wrapping_add(8_i64)));
            let _ = qmemcpy(&[l.v1278, l.v1312, 24_i64]);
            let _ = sub_665ac0(&[0_i64, (0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(4_i64)), 0_i64]);
            return Some(if ((l.s2.wrapping_add(0_i64)) != 255_i64) { 851 } else { 853 });
        }
        851 => {
            let _ = sub_653b30(&[0_i64]);
            return Some(848);
        }
        852 => {
            return Some(853);
        }
        853 => {
            let _ = qmemcpy(&[l.n, (l.s2.wrapping_add(24_i64)), 24_i64]);
            let _ = (l.src, (l.s2.wrapping_add(8_i64)));
            let _ = sub_653b00(&[0_i64]);
            l.v1269 = l.v1115;
            let _ = sub_63e050(&[0_i64, 0_i64, (0_i64.wrapping_add(128_i64))]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 854 } else { 856 });
        }
        854 => {
            let _ = sub_653b30(&[0_i64]);
            return Some(3233);
        }
        855 => {
            return Some(856);
        }
        856 => {
            l.v1294 = ((l.ptr.wrapping_add(2_i64)).wrapping_add(1_i64));
            l.v1293 = (((l.ptr.wrapping_add(1_i64)).wrapping_add(8_i64)) as i128);
            l.v1292 = ((l.ptr.wrapping_add(8_i64)) as i128);
            let _ = sub_6490f0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 857 } else { 859 });
        }
        857 => {
            let _ = sub_653b30(&[0_i64]);
            return Some(3232);
        }
        858 => {
            return Some(859);
        }
        859 => {
            l.v1299 = ((l.ptr.wrapping_add(2_i64)).wrapping_add(1_i64));
            let _ = (0_i64, ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)));
            return Some(if (((l.v1292 as i64).wrapping_add(0_i64)) != 0_i64) { 860 } else { 881 });
        }
        860 => {
            l.v1136 = ((((l.v1275 as i64).wrapping_add(0_i64)).wrapping_add(69888_i64)) as u64);
            l.v1137 = (sub_13d0980(&[0_i64, ((0_i64.wrapping_add(0_i64)).wrapping_add(69888_i64))]) as u8);
            l.v1138 = ((0_i64.wrapping_add(0_i64)) as i8);
            return Some(if ((((l.v1137 as i64) | (if ((0_i64.wrapping_add(0_i64)) == 0_i64) { 1_i64 } else { 0_i64 })) == 0_i64) && (sub_13d0980(&[0_i64, 0_i64]) == 0_i64)) { 861 } else { 863 });
        }
        861 => {
            l.v1141 = l.v1269;
            l.v1264 = (sub_873560(&[0_i64, 0_i64]) as f64);
            let _ = (((l.v1142 as i64).wrapping_add(0_i64)), sub_873560(&[0_i64, 0_i64]));
            let _ = (((l.v1143 as i64).wrapping_add(0_i64)), (l.v1264 as i64));
            l.v1140 = (((((_mm_cmpeq_sd(&[(l.v1142 as i64), (l.v1143 as i64)]).wrapping_add(0_i64)) as u8) as i64) & 1_i64) as i8);
            return Some(886);
        }
        862 => {
            return Some(863);
        }
        863 => {
            return Some(if (sub_13d0980(&[0_i64, 0_i64]) == 0_i64) { 864 } else { 880 });
        }
        864 => {
            l.v1139 = (sub_873560(&[0_i64, 0_i64]) as f64);
            return Some(865);
        }
        865 => {
            return Some(if ((l.v1139 as i64) != ((-1.0_f64).to_bits() as i64)) { 866 } else { 868 });
        }
        866 => {
            return Some(3231);
        }
        867 => {
            return Some(868);
        }
        868 => {
            return Some(869);
        }
        869 => {
            let _ = sub_62e590(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 870 } else { 872 });
        }
        870 => {
            let _ = sub_653e60(&[0_i64]);
            return Some(3231);
        }
        871 => {
            return Some(872);
        }
        872 => {
            let _ = ((0_i64.wrapping_add(2_i64)), ((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)));
            let _ = (0_i64, (l.ptr.wrapping_add(8_i64)));
            let _ = sub_62e590(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.s2.wrapping_add(0_i64)) == 255_i64) { 873 } else { 877 });
        }
        873 => {
            l.v1302 = (l.s2.wrapping_add(24_i64));
            l.v1301 = ((l.s2.wrapping_add(8_i64)) as i128);
            let _ = sub_6490f0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((((l.v1278.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 874 } else { 876 });
        }
        874 => {
            return Some(3238);
        }
        875 => {
            return Some(876);
        }
        876 => {
            let _ = sub_653b30(&[0_i64]);
            let _ = sub_653b00(&[0_i64]);
            return Some(878);
        }
        877 => {
            let _ = sub_653e60(&[0_i64]);
            return Some(878);
        }
        878 => {
            let _ = sub_653b00(&[0_i64]);
            return Some(3231);
        }
        879 => {
            return Some(880);
        }
        _ => None,
    }
}

// split-helper 23/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=880..920
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part22(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13d0980 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_873560 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        880 => {
            return Some(882);
        }
        881 => {
            l.v1138 = ((0_i64.wrapping_add(0_i64)) as i8);
            return Some(882);
        }
        882 => {
            return Some(if ((l.v1138 as i64) == 0_i64) { 883 } else { 885 });
        }
        883 => {
            let _ = sub_873560(&[0_i64, 0_i64]);
            return Some(869);
        }
        884 => {
            return Some(885);
        }
        885 => {
            l.v1140 = (sub_13d0980(&[0_i64, ((0_i64.wrapping_add(0_i64)).wrapping_add(69888_i64))]) as i8);
            return Some(886);
        }
        886 => {
            l.v1139 = (sub_873560(&[0_i64, 0_i64]) as f64);
            return Some(if ((l.v1140 as i64) != 0_i64) { 887 } else { 889 });
        }
        887 => {
            return Some(869);
        }
        888 => {
            return Some(889);
        }
        889 => {
            return Some(865);
        }
        890 => {
            return Some(891);
        }
        891 => {
            return Some(if (((l.a1 as i64).wrapping_add(57440_i64)) == 2_i64) { 892 } else { 922 });
        }
        892 => {
            l.v20 = (l.a3.wrapping_add(8_i64));
            l.v21 = (5_i64 as u64);
            return Some(if ((l.v20 ^ -9223372036854775808_i64) < 10_i64) { 893 } else { 894 });
        }
        893 => {
            l.v21 = ((l.v20 ^ -9223372036854775808_i64) as u64);
            return Some(894);
        }
        894 => {
            return Some(match (l.v21 as i64) {
                0_i64 => 896, /* unrecovered variant at 0x863ca0 */
                _ => 919, /* unrecovered default arm at 0x863ca0 */
            });
        }
        895 => {
            return Some(896);
        }
        896 => {
            return Some(912);
        }
        897 => {
            return Some(898);
        }
        898 => {
            l.v22 = ((l.a3.wrapping_add(16_i64)) as u8);
            return Some(921);
        }
        899 => {
            return Some(900);
        }
        900 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v253 = ((l.a3.wrapping_add(24_i64)) as u64);
            return Some(if ((l.a3.wrapping_add(16_i64)) != 0_i64) { 901 } else { 902 });
        }
        901 => {
            l.v255 = ((l.v253 as i64) as f64);
            return Some(903);
        }
        902 => {
            l.v254 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v253 as i64), 0_i64]), 0_i64]) as i128);
            l.v255 = (((_mm_unpackhi_pd(&[(l.v254 as i64), (l.v254 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v254 as i64).wrapping_add(0_i64)))) as f64);
            return Some(903);
        }
        903 => {
            l.v22 = ((if ((l.v255 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as u8);
            return Some(921);
        }
        904 => {
            return Some(905);
        }
        905 => {
            return Some(if ((l.a3.wrapping_add(16_i64)) != ((0.0_f64).to_bits() as i64)) { 906 } else { 908 });
        }
        906 => {
            return Some(914);
        }
        907 => {
            return Some(908);
        }
        908 => {
            return Some(912);
        }
        909 => {
            return Some(910);
        }
        910 => {
            return Some(if ((l.a3.wrapping_add(16_i64)) == ((0.0_f64).to_bits() as i64)) { 911 } else { 913 });
        }
        911 => {
            return Some(912);
        }
        912 => {
            l.v22 = (0_i64 as u8);
            return Some(915);
        }
        913 => {
            return Some(914);
        }
        914 => {
            l.v22 = (1_i64 as u8);
            return Some(915);
        }
        915 => {
            return Some(921);
        }
        916 => {
            return Some(917);
        }
        917 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v22 = ((if ((l.a3.wrapping_add(((8_i64.wrapping_mul((if (l.v20 == -1_i64) { 1_i64 } else { 0_i64 }))).wrapping_add(24_i64)))) != 0_i64) { 1_i64 } else { 0_i64 }) as u8);
            return Some(921);
        }
        918 => {
            return Some(919);
        }
        919 => {
            l.v22 = (1_i64 as u8);
            return Some(921);
        }
        _ => None,
    }
}

// split-helper 24/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=920..960
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part23(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_852290 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        920 => {
            return Some(921);
        }
        921 => {
            let _ = sub_852290(&[(l.a1 as i64), 0_i64]);
            return Some(922);
        }
        922 => {
            return None;
        }
        923 => {
            return Some(924);
        }
        924 => {
            let _ = (((l.a1 as i64).wrapping_add(54360_i64)), 1_i64);
            let _ = (((l.a1 as i64).wrapping_add(54368_i64)), ((l.a4 as i64).wrapping_add(0_i64)));
            return Some(if (((l.a1 as i64).wrapping_add(57407_i64)) != 0_i64) { 925 } else { 927 });
        }
        925 => {
            return None;
        }
        926 => {
            return Some(927);
        }
        927 => {
            l.v16 = (((l.a3.wrapping_add(8_i64)) ^ -9223372036854775808_i64) as u64);
            return Some(match (l.v16 as i64) {
                0_i64 => 929, /* unrecovered variant at 0x863ca0 */
                _ => 938, /* unrecovered default arm at 0x863ca0 */
            });
        }
        928 => {
            return Some(929);
        }
        929 => {
            l.v18 = ((l.a3.wrapping_add(16_i64)) as f64);
            return Some(940);
        }
        930 => {
            return Some(931);
        }
        931 => {
            l.v18 = ((l.a3.wrapping_add(16_i64)) as f64);
            return Some(940);
        }
        932 => {
            return Some(933);
        }
        933 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v17 = ((l.a3.wrapping_add(24_i64)) as u64);
            return Some(if ((l.a3.wrapping_add(16_i64)) != 0_i64) { 934 } else { 935 });
        }
        934 => {
            l.v18 = ((l.v17 as i64) as f64);
            return Some(936);
        }
        935 => {
            l.v519 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v17 as i64), 0_i64]), 0_i64]) as i128);
            l.v18 = (((_mm_unpackhi_pd(&[(l.v519 as i64), (l.v519 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v519 as i64).wrapping_add(0_i64)))) as f64);
            return Some(936);
        }
        936 => {
            return Some(940);
        }
        937 => {
            return Some(938);
        }
        938 => {
            return None;
        }
        939 => {
            return Some(940);
        }
        940 => {
            return Some(if ((l.v18 as i64) > ((0.0_f64).to_bits() as i64)) { 941 } else { 942 });
        }
        941 => {
            let _ = (((l.a1 as i64).wrapping_add(57208_i64)), (l.v18 as i64));
            return Some(942);
        }
        942 => {
            return None;
        }
        943 => {
            return Some(944);
        }
        944 => {
            l.v38 = (((l.a3.wrapping_add(8_i64)) ^ -9223372036854775808_i64) as u64);
            return Some(match (l.v38 as i64) {
                0_i64 => 946, /* unrecovered variant at 0x863ca0 */
                _ => 955, /* unrecovered default arm at 0x863ca0 */
            });
        }
        945 => {
            return Some(946);
        }
        946 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v101 = ((l.a3.wrapping_add(24_i64)) as u64);
            return Some(if ((l.a3.wrapping_add(16_i64)) != 0_i64) { 947 } else { 948 });
        }
        947 => {
            let _ = (((l.a5 as i64).wrapping_add(0_i64)), (l.v101 as i64));
            return Some(949);
        }
        948 => {
            l.a4 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v101 as i64), 0_i64]), 0_i64]) as i128);
            l.a5 = (_mm_unpackhi_pd(&[(l.a4 as i64), (l.a4 as i64)]) as i128);
            let _ = (((l.a5 as i64).wrapping_add(0_i64)), (((l.a5 as i64).wrapping_add(0_i64)).wrapping_add(((l.a4 as i64).wrapping_add(0_i64)))));
            return Some(949);
        }
        949 => {
            return Some(957);
        }
        950 => {
            return Some(951);
        }
        951 => {
            let _ = (((l.a4 as i64).wrapping_add(0_i64)), (l.a3.wrapping_add(16_i64)));
            let _ = (((l.a5 as i64).wrapping_add(0_i64)), (l.a4 as i64));
            return Some(957);
        }
        952 => {
            return Some(953);
        }
        953 => {
            l.a5 = ((l.a3.wrapping_add(16_i64)) as i128);
            return Some(957);
        }
        954 => {
            return Some(955);
        }
        955 => {
            l.a5 = (-4616189618054758400_i64 as i128);
            return Some(957);
        }
        956 => {
            return Some(957);
        }
        957 => {
            return Some(if ((0_i64.wrapping_add((l.a1 as i64))) == -1_i64) { 958 } else { 959 });
        }
        958 => {
            let _ = ({ let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.a1 as i64).wrapping_add(43480_i64))]); 0_i64 }); ({ let _ = (0_i64.wrapping_add(0_i64)); (0_i64.wrapping_add(0_i64)) }) });
            return Some(966);
        }
        959 => {
            l.v225 = ((l.a1 as i64).wrapping_add(48_i64));
            l.v226 = ((l.a1 as i64).wrapping_add(56_i64));
            l.v227 = ((l.a1 as i64).wrapping_add(43480_i64));
            l.v228 = (l.v12.wrapping_add(43488_i64));
            l.v1275 = ((l.a5 as i64) as i128);
            l.v229 = 0_i64;
            return Some(if (((l.v1275 as i64) >= ((0.0_f64).to_bits() as i64)) && (((l.v226 | (l.v225 ^ 2_i64)) != 0_i64) && (l.v229 != 0_i64))) { 960 } else { 965 });
        }
        _ => None,
    }
}

// split-helper 25/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=960..1000
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part24(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_movelh_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_79d450 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        960 => {
            l.v230 = (l.v11.wrapping_add(48_i64));
            l.v231 = (l.v12.wrapping_add(48_i64));
            l.v232 = (l.v12.wrapping_add(83104_i64));
            l.v233 = 0_i64;
            return Some(if ((l.v1275 as i64) >= ((0.0_f64).to_bits() as i64)) { 961 } else { 962 });
        }
        961 => {
            l.v233 = (l.v1275 as i64);
            return Some(962);
        }
        962 => {
            l.v234 = -1_i64;
            return Some(if ((l.v1275 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 963 } else { 964 });
        }
        963 => {
            l.v234 = l.v233;
            return Some(964);
        }
        964 => {
            let _ = sub_79d450(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(965);
        }
        965 => {
            return Some(966);
        }
        966 => {
            return None;
        }
        967 => {
            return Some(968);
        }
        968 => {
            return Some(if ((l.a3.wrapping_add(1_i64)) != 0_i64) { 969 } else { 971 });
        }
        969 => {
            return None;
        }
        970 => {
            return Some(971);
        }
        971 => {
            l.v39 = (((l.a1 as i64).wrapping_add(42664_i64)) as u64);
            l.v40 = (1_i64 as i8);
            return Some(if ((l.v39 as i64) == 0_i64) { 972 } else { 977 });
        }
        972 => {
            l.v43 = 0_i64;
            return Some(973);
        }
        973 => {
            l.v184 = (((l.v1275 as i64).wrapping_add(0_i64)) as u64);
            let _ = ((((l.v1275 as i64).wrapping_add(0_i64)).wrapping_add(49152_i64)), 1_i64);
            let _ = (((l.v184 as i64).wrapping_add(49160_i64)), -4615741251255708988_i64);
            let _ = (((l.v184 as i64).wrapping_add(49168_i64)), 0_i64);
            let _ = (((l.v184 as i64).wrapping_add(49184_i64)), 0_i64);
            let _ = (((l.v184 as i64).wrapping_add(54344_i64)), 1_i64);
            let _ = (((l.v184 as i64).wrapping_add(54352_i64)), (((l.a4 as i64).wrapping_add(0_i64)).wrapping_add(((3000.0_f64).to_bits() as i64))));
            let _ = (((l.v184 as i64).wrapping_add(39064_i64)), 0_i64);
            return Some(if ((l.v40 as i64) == 0_i64) { 974 } else { 975 });
        }
        974 => {
            let _ = free(&[0_i64]);
            return Some(975);
        }
        975 => {
            return None;
        }
        976 => {
            return Some(977);
        }
        977 => {
            let _ = ((l.size.wrapping_add(0_i64)), ((l.a4 as i64).wrapping_add(0_i64)));
            l.v41 = ((l.a1 as i64).wrapping_add(42656_i64));
            l.v9 = (4_i64.wrapping_mul((l.v39 as i64)));
            l.v42 = sub_308640(&[(0_i64.wrapping_mul((l.v39 as i64))), 0_i64]);
            return Some(if (l.v42 == 0_i64) { 978 } else { 980 });
        }
        978 => {
            return Some(1072);
        }
        979 => {
            return Some(980);
        }
        980 => {
            l.v43 = l.v42;
            return Some(if ((l.v39 as i64) >= 8_i64) { 981 } else { 987 });
        }
        981 => {
            l.v44 = (((l.v39 as i64) & -8_i64) as u64);
            l.v172 = (l.v41.wrapping_add(36840_i64));
            l.v173 = 0_i64;
            return Some(982);
        }
        982 => {
            l.v174 = (_mm_movelh_ps(&[_mm_unpacklo_ps(&[(l.v172.wrapping_sub(3462_i64)), (l.v172.wrapping_sub(2308_i64))]), _mm_unpacklo_ps(&[(l.v172.wrapping_sub(1154_i64)), l.v172])]) as i128);
            let _ = ((l.v43.wrapping_add((4_i64.wrapping_mul(l.v173)))), _mm_unpacklo_pd(&[_mm_unpacklo_ps(&[(l.v172.wrapping_sub(8078_i64)), (l.v172.wrapping_sub(6924_i64))]), _mm_unpacklo_ps(&[(l.v172.wrapping_sub(5770_i64)), (l.v172.wrapping_sub(4616_i64))])]));
            let _ = ((l.v43.wrapping_add(((4_i64.wrapping_mul(l.v173)).wrapping_add(16_i64)))), (l.v174 as i64));
            l.v173 = (l.v173 as i64).wrapping_add(8_i64);
            l.v172 = (l.v172 as i64).wrapping_add(9232_i64);
            return Some(if ((l.v44 as i64) != l.v173) { 982 } else { 983 });
        }
        983 => {
            let _ = (((l.a4 as i64).wrapping_add(0_i64)), (l.size.wrapping_add(0_i64)));
            return Some(if ((l.v39 as i64) == (l.v44 as i64)) { 984 } else { 986 });
        }
        984 => {
            return Some(991);
        }
        985 => {
            return Some(986);
        }
        986 => {
            return Some(988);
        }
        987 => {
            l.v44 = (0_i64 as u64);
            let _ = (((l.a4 as i64).wrapping_add(0_i64)), (l.size.wrapping_add(0_i64)));
            return Some(988);
        }
        988 => {
            l.v175 = (l.v41.wrapping_add(((4616_i64.wrapping_mul((l.v44 as i64))).wrapping_add(4528_i64))));
            return Some(989);
        }
        989 => {
            let _ = ((l.v43.wrapping_add((4_i64.wrapping_mul(0_i64)))), l.v175);
            l.v175 = (l.v175 as i64).wrapping_add(1154_i64);
            return Some(if ((l.v39 as i64) != (l.v44 as i64)) { 989 } else { 990 });
        }
        990 => {
            return Some(991);
        }
        991 => {
            l.v176 = (((l.v1275 as i64).wrapping_add(0_i64)).wrapping_add(42664_i64));
            return Some(if (l.v176 != 0_i64) { 992 } else { 1001 });
        }
        992 => {
            l.v177 = (((l.v1275 as i64).wrapping_add(0_i64)).wrapping_add(42656_i64));
            l.v178 = (4616_i64.wrapping_mul(l.v176));
            l.v179 = (((4616_i64.wrapping_mul(l.v176)).wrapping_sub(4616_i64)) as u64);
            l.v180 = l.v177;
            return Some(if ((((((8184343991108570561_i64.wrapping_mul((l.v179 as i64))).wrapping_shr((64_i64 as u32))).wrapping_shr((11_i64 as u32))).wrapping_add(1_i64)) & 7_i64) != 0_i64) { 993 } else { 996 });
        }
        993 => {
            l.v181 = (4616_i64.wrapping_mul((((((8184343991108570561_i64.wrapping_mul((l.v179 as i64))).wrapping_shr((64_i64 as u32))).wrapping_shr((11_i64 as u32))).wrapping_add(1_i64)) & 7_i64)));
            l.v180 = (((l.v1275 as i64).wrapping_add(0_i64)).wrapping_add(42656_i64));
            return Some(994);
        }
        994 => {
            let _ = ((l.v180.wrapping_add(4550_i64)), 0_i64);
            l.v180 = (l.v180 as i64).wrapping_add(4616_i64);
            l.v181 = (l.v181 as i64).wrapping_sub(4616_i64);
            return Some(if (l.v181 != 0_i64) { 994 } else { 995 });
        }
        995 => {
            return Some(996);
        }
        996 => {
            return Some(if ((l.v179 as i64) >= 32312_i64) { 997 } else { 1000 });
        }
        997 => {
            l.v182 = (l.v177.wrapping_add(l.v178));
            return Some(998);
        }
        998 => {
            let _ = ((l.v180.wrapping_add(4550_i64)), 0_i64);
            let _ = ((l.v180.wrapping_add(9166_i64)), 0_i64);
            let _ = ((l.v180.wrapping_add(13782_i64)), 0_i64);
            let _ = ((l.v180.wrapping_add(18398_i64)), 0_i64);
            let _ = ((l.v180.wrapping_add(23014_i64)), 0_i64);
            let _ = ((l.v180.wrapping_add(27630_i64)), 0_i64);
            let _ = ((l.v180.wrapping_add(32246_i64)), 0_i64);
            let _ = ((l.v180.wrapping_add(36862_i64)), 0_i64);
            l.v180 = (l.v180 as i64).wrapping_add(36928_i64);
            return Some(if (l.v180 != l.v182) { 998 } else { 999 });
        }
        999 => {
            return Some(1000);
        }
        _ => None,
    }
}

// split-helper 26/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=1000..1040
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part25(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7111f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_afdcf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e17207 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1000 => {
            return Some(1001);
        }
        1001 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[(((l.v1275 as i64).wrapping_add(0_i64)).wrapping_add(48_i64))]), 0_i64])]) == 65535_i64) { 1002 } else { 1003 });
        }
        1002 => {
            l.v40 = (0_i64 as i8);
            return Some(1006);
        }
        1003 => {
            l.v183 = 0_i64;
            return Some(1004);
        }
        1004 => {
            let _ = sub_7111f0(&[((0_i64.wrapping_add(0_i64)).wrapping_add(52544_i64)), ((0_i64.wrapping_add(0_i64)).wrapping_add(48_i64)), (0_i64.wrapping_add(l.v183)), (0_i64.wrapping_add(0_i64))]);
            l.v183 = (l.v183 as i64).wrapping_add(4_i64);
            return Some(if (l.v9 != l.v183) { 1004 } else { 1005 });
        }
        1005 => {
            let _ = free(&[0_i64]);
            let _ = (((l.a4 as i64).wrapping_add(0_i64)), (l.size.wrapping_add(0_i64)));
            return Some(1006);
        }
        1006 => {
            return Some(973);
        }
        1007 => {
            return Some(1008);
        }
        1008 => {
            let _ = ((l.size.wrapping_add(0_i64)), ((l.a4 as i64).wrapping_add(0_i64)));
            let _ = (((l.a1 as i64).wrapping_add(57407_i64)), 0_i64);
            l.v67 = (((l.a1 as i64).wrapping_add(57440_i64)) as i32);
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.a1 as i64).wrapping_add(36224_i64))]); 0_i64 });
            let _ = (((l.a1 as i64).wrapping_add(34088_i64)), 0_i64);
            let _ = (((l.a1 as i64).wrapping_add(34090_i64)), 0_i64);
            let _ = (((l.a1 as i64).wrapping_add(34097_i64)), 0_i64);
            let _ = (((l.a1 as i64).wrapping_add(34091_i64)), ((l.a1 as i64).wrapping_add(36436_i64)));
            let _ = (((l.a1 as i64).wrapping_add(34095_i64)), 0_i64);
            let _ = (((l.a1 as i64).wrapping_add(36441_i64)), 257_i64);
            let _ = (((l.a1 as i64).wrapping_add(36443_i64)), 1_i64);
            return Some(if ((l.v67 as i64) == 2_i64) { 1009 } else { 1010 });
        }
        1009 => {
            let _ = sub_e17207(&[(0_i64.wrapping_add(19232_i64)), (0_i64.wrapping_add(12080_i64)), (0_i64.wrapping_add(19888_i64)), 0_i64, 0_i64, (0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(0_i64))]);
            return Some(1010);
        }
        1010 => {
            l.v9 = (l.v11.wrapping_add(8_i64));
            let _ = sub_afdcf0(&[(0_i64.wrapping_add(43712_i64)), 0_i64]);
            return Some(if ((l.v12.wrapping_add(12073_i64)) != 0_i64) { 1011 } else { 1012 });
        }
        1011 => {
            l.v68 = ((l.size.wrapping_add(((2000.0_f64).to_bits() as i64))) as f64);
            let _ = ((l.v12.wrapping_add(54656_i64)), 1_i64);
            let _ = ((l.v12.wrapping_add(54664_i64)), (l.v68 as i64));
            return Some(1012);
        }
        1012 => {
            l.v69 = (5_i64 as u64);
            return Some(if ((l.v9 ^ -9223372036854775808_i64) < 10_i64) { 1013 } else { 1014 });
        }
        1013 => {
            l.v69 = ((l.v9 ^ -9223372036854775808_i64) as u64);
            return Some(1014);
        }
        1014 => {
            return Some(match (l.v69 as i64) {
                0_i64 => 1016, /* unrecovered variant at 0x863ca0 */
                _ => 1046, /* unrecovered default arm at 0x863ca0 */
            });
        }
        1015 => {
            return Some(1016);
        }
        1016 => {
            return None;
        }
        1017 => {
            return Some(1018);
        }
        1018 => {
            return Some(if ((l.v11.wrapping_add(16_i64)) == 0_i64) { 1019 } else { 1021 });
        }
        1019 => {
            return None;
        }
        1020 => {
            return Some(1021);
        }
        1021 => {
            return Some(1047);
        }
        1022 => {
            return Some(1023);
        }
        1023 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v208 = ((l.v11.wrapping_add(24_i64)) as u64);
            return Some(if ((l.v11.wrapping_add(16_i64)) != 0_i64) { 1024 } else { 1025 });
        }
        1024 => {
            l.v210 = ((l.v208 as i64) as f64);
            return Some(1026);
        }
        1025 => {
            l.v209 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v208 as i64), 0_i64]), 0_i64]) as i128);
            l.v210 = (((_mm_unpackhi_pd(&[(l.v209 as i64), (l.v209 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v209 as i64).wrapping_add(0_i64)))) as f64);
            return Some(1026);
        }
        1026 => {
            return Some(if ((l.v210 as i64) != ((0.0_f64).to_bits() as i64)) { 1027 } else { 1029 });
        }
        1027 => {
            return Some(1047);
        }
        1028 => {
            return Some(1029);
        }
        1029 => {
            return None;
        }
        1030 => {
            return Some(1031);
        }
        1031 => {
            return Some(if ((l.v11.wrapping_add(16_i64)) == ((0.0_f64).to_bits() as i64)) { 1032 } else { 1034 });
        }
        1032 => {
            return None;
        }
        1033 => {
            return Some(1034);
        }
        1034 => {
            return Some(1047);
        }
        1035 => {
            return Some(1036);
        }
        1036 => {
            return Some(if ((l.v11.wrapping_add(16_i64)) == ((0.0_f64).to_bits() as i64)) { 1037 } else { 1039 });
        }
        1037 => {
            return None;
        }
        1038 => {
            return Some(1039);
        }
        1039 => {
            return Some(1047);
        }
        _ => None,
    }
}

// split-helper 27/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=1040..1080
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part26(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_a9d000 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b765a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1040 => {
            return Some(1041);
        }
        1041 => {
            return Some(if ((l.v9.wrapping_add(((8_i64.wrapping_mul((if (l.v9 == -1_i64) { 1_i64 } else { 0_i64 }))).wrapping_add(16_i64)))) == 0_i64) { 1042 } else { 1044 });
        }
        1042 => {
            return None;
        }
        1043 => {
            return Some(1044);
        }
        1044 => {
            return Some(1047);
        }
        1045 => {
            return Some(1046);
        }
        1046 => {
            return Some(1047);
        }
        1047 => {
            l.v387 = (((l.v12.wrapping_add(42544_i64)).wrapping_add(1816_i64)) as u8);
            let _ = ((l.v1324.wrapping_add(0_i64)), -1_i64);
            let _ = sub_b765a0(&[0_i64, (0_i64.wrapping_add(8_i64))]);
            l.v388 = malloc(&[0_i64]);
            return Some(if (l.v388 == 0_i64) { 1048 } else { 1050 });
        }
        1048 => {
            return Some(3030);
        }
        1049 => {
            return Some(1050);
        }
        1050 => {
            let _ = ((l.v388.wrapping_add(3_i64)), 842281524_i64);
            let _ = (l.v388, 878994723_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 7_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v388);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 7_i64);
            let _ = sub_a9d000(&[(0_i64.wrapping_add(26296_i64)), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(1052);
        }
        1051 => {
            return Some(1052);
        }
        1052 => {
            return None;
        }
        1053 => {
            return Some(1054);
        }
        1054 => {
            let _ = (((l.a1 as i64).wrapping_add(57406_i64)), 0_i64);
            l.v61 = ((l.a3.wrapping_add(8_i64)) as f64);
            let _ = (((l.v1276 as i64).wrapping_add(0_i64)), (l.v61 as i64));
            return Some(if (0_i64 > 2_i64) { 1055 } else { 1060 });
        }
        1055 => {
            let _ = (l.s2, (l.v61 as i64));
            let _ = ((l.s2.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.s2.wrapping_add(16_i64)), ((l.v61 as i64).wrapping_add(40_i64)));
            let _ = ((l.s2.wrapping_add(24_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(3_i64)).wrapping_add(0_i64)), 3_i64);
            let _ = (((l.ptr.wrapping_add(3_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v1266 as i64), 18_i64);
            let _ = ((l.v1267 as i64), 0_i64);
            let _ = (((l.v1267 as i64).wrapping_add(1_i64)), l.s2);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(1_i64)), 30_i64);
            let _ = (((l.v1266 as i64).wrapping_add(1_i64)), 8345121456129_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 1056 } else { 1057 });
        }
        1056 => {
            let _ = (0_i64, 0_i64);
            return Some(1057);
        }
        1057 => {
            l.v63 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 1058 } else { 1059 });
        }
        1058 => {
            l.v63 = 0_i64;
            return Some(1059);
        }
        1059 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [0_i64, 0_i64]); 0_i64 });
            l.v61 = (((l.v1276 as i64).wrapping_add(0_i64)) as f64);
            return Some(1060);
        }
        1060 => {
            return Some(if ((l.v12.wrapping_add(42672_i64)) == 1_i64) { 1061 } else { 1068 });
        }
        1061 => {
            l.v64 = ((l.v12.wrapping_add(42676_i64)) as i32);
            l.v65 = (l.v12.wrapping_add(42656_i64));
            l.v66 = (4616_i64.wrapping_mul((l.v12.wrapping_add(42664_i64))));
            return Some(1062);
        }
        1062 => {
            return Some(if (l.v66 != 0_i64) { 1063 } else { 1067 });
        }
        1063 => {
            l.v66 = (l.v66 as i64).wrapping_sub(4616_i64);
            l.v120 = ((if ((l.v65.wrapping_add(4528_i64)) == (l.v64 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v65 = (l.v65 as i64).wrapping_add(4616_i64);
            return Some(if ((l.v120 as i64) != 0_i64) { 1064 } else { 1066 });
        }
        1064 => {
            l.v1314 = ((l.v64 as i64) as f64);
            l.v64 = ((((((l.v64 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as i32);
            l.v1296 = ((l.v64 as i64) as i32);
            return Some(1069);
        }
        1065 => {
            return Some(1066);
        }
        1066 => {
            return Some(1062);
        }
        1067 => {
            return Some(1068);
        }
        1068 => {
            l.v1296 = (0_i64 as i32);
            return Some(1069);
        }
        1069 => {
            l.v73 = (l.v12.wrapping_add(42544_i64));
            return Some(if ((l.v73.wrapping_add(142_i64)) == -1_i64) { 1070 } else { 1093 });
        }
        1070 => {
            l.v1269 = malloc(&[0_i64]);
            return Some(if (l.v1269 == 0_i64) { 1071 } else { 1074 });
        }
        1071 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(1072);
        }
        1072 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(1073);
        }
        1073 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(1074);
        }
        1074 => {
            l.v7 = 3_i64;
            l.v85 = malloc(&[0_i64]);
            l.v6 = l.v1269;
            return Some(if (l.v85 == 0_i64) { 1075 } else { 1077 });
        }
        1075 => {
            return Some(3262);
        }
        1076 => {
            return Some(1077);
        }
        1077 => {
            let _ = ((l.v85.wrapping_add(2_i64)), 100_i64);
            let _ = (l.v85, 26995_i64);
            let _ = (l.v6, 3_i64);
            let _ = ((l.v6.wrapping_add(8_i64)), l.v85);
            let _ = ((l.v6.wrapping_add(16_i64)), 3_i64);
            l.v7 = 4_i64;
            l.v86 = malloc(&[0_i64]);
            return Some(if (l.v86 == 0_i64) { 1078 } else { 1080 });
        }
        1078 => {
            return Some(3262);
        }
        1079 => {
            return Some(1080);
        }
        _ => None,
    }
}

// split-helper 28/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=1080..1120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part27(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1080 => {
            let _ = (l.v86, 1701667182_i64);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = ((l.v6.wrapping_add(24_i64)), 4_i64);
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            let _ = ((l.v6.wrapping_add(32_i64)), l.v86);
            let _ = ((l.v6.wrapping_add(40_i64)), 4_i64);
            l.v7 = 5_i64;
            l.v87 = malloc(&[0_i64]);
            return Some(if (l.v87 == 0_i64) { 1081 } else { 1083 });
        }
        1081 => {
            return Some(3262);
        }
        1082 => {
            return Some(1083);
        }
        1083 => {
            let _ = ((l.v87.wrapping_add(4_i64)), 101_i64);
            let _ = (l.v87, 1919902579_i64);
            let _ = ((l.v6.wrapping_add(48_i64)), 5_i64);
            let _ = ((l.v6.wrapping_add(56_i64)), l.v87);
            let _ = ((l.v6.wrapping_add(64_i64)), 5_i64);
            l.v7 = 5_i64;
            l.v88 = malloc(&[0_i64]);
            return Some(if (l.v88 == 0_i64) { 1084 } else { 1086 });
        }
        1084 => {
            return Some(3262);
        }
        1085 => {
            return Some(1086);
        }
        1086 => {
            let _ = ((l.v88.wrapping_add(4_i64)), 115_i64);
            let _ = (l.v88, 1819044203_i64);
            let _ = ((l.v6.wrapping_add(72_i64)), 5_i64);
            let _ = ((l.v6.wrapping_add(80_i64)), l.v88);
            let _ = ((l.v6.wrapping_add(88_i64)), 5_i64);
            l.v7 = 6_i64;
            l.v89 = malloc(&[0_i64]);
            return Some(if (l.v89 == 0_i64) { 1087 } else { 1089 });
        }
        1087 => {
            return Some(3262);
        }
        1088 => {
            return Some(1089);
        }
        1089 => {
            let _ = ((l.v89.wrapping_add(2_i64)), 29544_i64);
            let _ = (l.v89, 1952540004_i64);
            let _ = ((l.v6.wrapping_add(96_i64)), 6_i64);
            let _ = ((l.v6.wrapping_add(104_i64)), l.v89);
            let _ = ((l.v6.wrapping_add(112_i64)), 6_i64);
            l.v7 = 6_i64;
            l.v90 = malloc(&[0_i64]);
            return Some(if (l.v90 == 0_i64) { 1090 } else { 1092 });
        }
        1090 => {
            return Some(3262);
        }
        1091 => {
            return Some(1092);
        }
        1092 => {
            let _ = ((l.v90.wrapping_add(2_i64)), 25714_i64);
            let _ = (l.v90, 1635214706_i64);
            let _ = ((l.v6.wrapping_add(120_i64)), 6_i64);
            let _ = ((l.v6.wrapping_add(128_i64)), l.v90);
            let _ = ((l.v6.wrapping_add(136_i64)), 6_i64);
            let _ = ((l.size.wrapping_add(0_i64)), 6_i64);
            l.v61 = (((l.v1276 as i64).wrapping_add(0_i64)) as f64);
            return Some(1112);
        }
        1093 => {
            l.v74 = (l.v73.wrapping_add(144_i64));
            return Some(if (l.v74 != 0_i64) { 1094 } else { 1110 });
        }
        1094 => {
            l.v6 = (l.v73.wrapping_add(143_i64));
            let _ = ((l.size.wrapping_add(0_i64)), (l.v73.wrapping_add(144_i64)));
            l.v1232 = (24_i64.wrapping_mul(l.v74));
            l.v1269 = sub_308640(&[(0_i64.wrapping_mul(l.v74)), 0_i64]);
            return Some(if (l.v1269 == 0_i64) { 1095 } else { 1098 });
        }
        1095 => {
            return Some(1096);
        }
        1096 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(3568);
        }
        1097 => {
            return Some(1098);
        }
        1098 => {
            l.v9 = 0_i64;
            l.v7 = 0_i64;
            l.v61 = (((l.v1276 as i64).wrapping_add(0_i64)) as f64);
            return Some(1099);
        }
        1099 => {
            return Some(if (l.v1232 == l.v9) { 1100 } else { 1102 });
        }
        1100 => {
            return Some(1109);
        }
        1101 => {
            return Some(1102);
        }
        1102 => {
            l.v8 = (l.v6.wrapping_add(16_i64));
            return Some(if (l.v8 != 0_i64) { 1103 } else { 1107 });
        }
        1103 => {
            l.v11 = (l.v6.wrapping_add(8_i64));
            l.v77 = malloc(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v6.wrapping_add(16_i64))]); 0_i64 })]);
            return Some(if (l.v77 == 0_i64) { 1104 } else { 1106 });
        }
        1104 => {
            return Some(3194);
        }
        1105 => {
            return Some(1106);
        }
        1106 => {
            l.v75 = l.v77;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v61 = (((l.v1276 as i64).wrapping_add(0_i64)) as f64);
            return Some(1108);
        }
        1107 => {
            l.v75 = 1_i64;
            return Some(1108);
        }
        1108 => {
            l.v7 = (l.v7 as i64).wrapping_add(1_i64) as i64;
            l.v6 = (l.v6 as i64).wrapping_add(24_i64);
            l.v76 = l.v1269;
            let _ = ((l.v1269.wrapping_add(l.v9)), l.v8);
            let _ = ((l.v76.wrapping_add((l.v9.wrapping_add(8_i64)))), l.v75);
            let _ = ((l.v76.wrapping_add((l.v9.wrapping_add(16_i64)))), l.v8);
            l.v9 = (l.v9 as i64).wrapping_add(24_i64);
            l.v12 = ((l.v1275 as i64).wrapping_add(0_i64));
            return Some(if ((l.size.wrapping_add(0_i64)) != l.v7) { 1099 } else { 1109 });
        }
        1109 => {
            return Some(1111);
        }
        1110 => {
            l.v1269 = 0_i64;
            let _ = ((l.size.wrapping_add(0_i64)), 0_i64);
            return Some(1111);
        }
        1111 => {
            return Some(1112);
        }
        1112 => {
            return Some(if ((l.v12.wrapping_add(55960_i64)) == -1_i64) { 1113 } else { 1114 });
        }
        1113 => {
            l.v1290 = (-1_i64 as u64);
            return Some(1121);
        }
        1114 => {
            l.v6 = (l.v12.wrapping_add(55976_i64));
            return Some(if (l.v6 != 0_i64) { 1115 } else { 1119 });
        }
        1115 => {
            l.v11 = (l.v12.wrapping_add(55968_i64));
            l.v102 = malloc(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v12.wrapping_add(55976_i64))]); 0_i64 })]);
            return Some(if (l.v102 == 0_i64) { 1116 } else { 1118 });
        }
        1116 => {
            return Some(3028);
        }
        1117 => {
            return Some(1118);
        }
        1118 => {
            l.v1300 = l.v102;
            l.v1290 = (l.v6 as u64);
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v61 = (((l.v1276 as i64).wrapping_add(0_i64)) as f64);
            return Some(1120);
        }
        1119 => {
            l.v1300 = (0_i64.wrapping_add(1_i64));
            l.v1290 = (0_i64 as u64);
            return Some(1120);
        }
        _ => None,
    }
}

// split-helper 29/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=1120..1160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part28(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7c7f40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edd251 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edd2e8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f1725e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1120 => {
            return Some(1121);
        }
        1121 => {
            return Some(if ((l.v12.wrapping_add(57440_i64)) != 2_i64) { 1122 } else { 1124 });
        }
        1122 => {
            return Some(1135);
        }
        1123 => {
            return Some(1124);
        }
        1124 => {
            l.v8 = (l.v12.wrapping_add(19888_i64));
            let _ = sub_f1725e(&[(0_i64.wrapping_add(19888_i64)), 0_i64, 0_i64]);
            return Some(if ((l.v12.wrapping_add(25024_i64)) == -1_i64) { 1125 } else { 1127 });
        }
        1125 => {
            return Some(1134);
        }
        1126 => {
            return Some(1127);
        }
        1127 => {
            let _ = sub_30da80(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(((l.v1275 as i64).wrapping_add(0_i64)).wrapping_add(25032_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(((l.v1275 as i64).wrapping_add(0_i64)).wrapping_add(25040_i64))]); 0_i64 })]);
            l.v103 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64));
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 1128 } else { 1130 });
        }
        1128 => {
            return Some(1134);
        }
        1129 => {
            return Some(1130);
        }
        1130 => {
            l.v7 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64));
            return Some(if (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)) == 16_i64) { 1131 } else { 3594 });
        }
        1131 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_loadu_si128(&[((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64))]), 0_i64])]) != 65535_i64) { 1132 } else { 3593 });
        }
        1132 => {
            return Some(1133);
        }
        1133 => {
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            return Some(1134);
        }
        1134 => {
            l.v12 = ((l.v1275 as i64).wrapping_add(0_i64));
            l.v61 = (((l.v1276 as i64).wrapping_add(0_i64)) as f64);
            return Some(1135);
        }
        1135 => {
            return Some(if ((l.v12.wrapping_add(34008_i64)) > 0_i64) { 1136 } else { 1137 });
        }
        1136 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v12.wrapping_add(34016_i64))]); 0_i64 })]);
            l.v61 = (((l.v1276 as i64).wrapping_add(0_i64)) as f64);
            return Some(1137);
        }
        1137 => {
            let _ = ((l.v12.wrapping_add(34008_i64)), -1_i64);
            let _ = ((l.v12.wrapping_add(54688_i64)), 0_i64);
            l.v1291 = ((l.v61 as i64).wrapping_add(40_i64));
            l.v390 = ((l.v61 as i64) as f64);
            let _ = sub_7c7f40(&[0_i64, (0_i64.wrapping_add(40_i64))]);
            l.v1288 = ((l.v390 as i64).wrapping_add(80_i64));
            let _ = sub_7c7f40(&[0_i64, (0_i64.wrapping_add(80_i64))]);
            let _ = sub_7c7f40(&[0_i64, (0_i64.wrapping_add(200_i64))]);
            let _ = sub_7c7f40(&[0_i64, (0_i64.wrapping_add(240_i64))]);
            l.v1295 = (l.v12.wrapping_add(25504_i64));
            l.v1289 = (l.v12.wrapping_add(25512_i64));
            l.v6 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 1138 } else { 1209 });
        }
        1138 => {
            return Some(match (0_i64.wrapping_add(0_i64)) {
                1_i64 => 1140, /* unrecovered variant at 0x863ca0 */
                2_i64 => 1142, /* unrecovered variant at 0x863ca0 */
                3_i64 => 1144, /* unrecovered variant at 0x863ca0 */
                4_i64 => 1146, /* unrecovered variant at 0x863ca0 */
                5_i64 => 1150, /* unrecovered variant at 0x863ca0 */
                _ => 1155, /* unrecovered default arm at 0x863ca0 */
            });
        }
        1139 => {
            return Some(1140);
        }
        1140 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            return Some(1147);
        }
        1141 => {
            return Some(1142);
        }
        1142 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            return Some(1147);
        }
        1143 => {
            return Some(1144);
        }
        1144 => {
            let _ = sub_30da80(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(3_i64))]);
            return Some(1147);
        }
        1145 => {
            return Some(1146);
        }
        1146 => {
            let _ = sub_edd251(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64))]);
            return Some(1147);
        }
        1147 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v6);
            l.v1313 = (0_i64 as i128);
            return Some(1148);
        }
        1148 => {
            let _ = (l.v1284, 0_i64);
            l.v1237 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(3591);
        }
        1149 => {
            return Some(1150);
        }
        1150 => {
            let _ = sub_edd2e8(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64))]);
            l.v403 = (0_i64.wrapping_add(1_i64));
            let _ = ((0_i64.wrapping_add(0_i64)), 5_i64);
            return Some(if ((0_i64.wrapping_add(1_i64)) == 0_i64) { 1151 } else { 1153 });
        }
        1151 => {
            return Some(1210);
        }
        1152 => {
            return Some(1153);
        }
        1153 => {
            l.v1236 = (0_i64.wrapping_add(2_i64));
            l.v7 = 0_i64;
            return Some(1155);
        }
        1154 => {
            return Some(1155);
        }
        1155 => {
            return Some(1156);
        }
        1156 => {
            l.v404 = (l.v403.wrapping_add(360_i64));
            let _ = ((l.v1284.wrapping_add(0_i64)), (l.v403.wrapping_add(626_i64)));
            l.v6 = (3_i64.wrapping_mul((8_i64.wrapping_mul((((l.v1284.wrapping_add(0_i64)) as u32) as i64)))));
            l.v405 = -1_i64;
            return Some(1157);
        }
        1157 => {
            return Some(if (l.v6 == 0_i64) { 1158 } else { 1164 });
        }
        1158 => {
            l.v405 = (l.v1284.wrapping_add(0_i64));
            return Some(1159);
        }
        1159 => {
            return Some(if (l.v1236 == 0_i64) { 1160 } else { 1162 });
        }
        _ => None,
    }
}

// split-helper 30/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=1160..1200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part29(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1160 => {
            return Some(1210);
        }
        1161 => {
            return Some(1162);
        }
        1162 => {
            l.v1236 = (l.v1236 as i64).wrapping_sub(1_i64) as i64;
            l.v403 = (l.v403.wrapping_add(((8_i64.wrapping_mul(l.v405)).wrapping_add(632_i64))));
            return Some(1156);
        }
        1163 => {
            return Some(1164);
        }
        1164 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v8 = (l.v404.wrapping_add(24_i64));
            l.v406 = ((l.v404.wrapping_add(16_i64)) as u64);
            l.v407 = (((l.v406 as i64).wrapping_sub(3_i64)) as u64);
            return Some(if ((l.v406 as i64) >= 3_i64) { 1165 } else { 1166 });
        }
        1165 => {
            l.v406 = (3_i64 as u64);
            return Some(1166);
        }
        1166 => {
            l.v9 = ((l.v407 as i64).wrapping_neg());
            l.v408 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v404.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v408 as i64) != 0_i64) { 1167 } else { 1168 });
        }
        1167 => {
            l.v9 = (l.v408 as i64);
            return Some(1168);
        }
        1168 => {
            l.v409 = (((if (l.v9 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v9 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v405 = (l.v405 as i64).wrapping_add(1_i64) as i64;
            l.v6 = (l.v6 as i64).wrapping_sub(24_i64);
            l.v404 = l.v8;
            return Some(if ((l.v409 as i64) == 1_i64) { 1157 } else { 1169 });
        }
        1169 => {
            return Some(if ((l.v409 as i64) != 0_i64) { 1170 } else { 1172 });
        }
        1170 => {
            return Some(1159);
        }
        1171 => {
            return Some(1172);
        }
        1172 => {
            l.v11 = ((32_i64.wrapping_mul(l.v405)).wrapping_add(l.v403));
            l.v391 = (0_i64 as i128);
            l.v392 = (1_i64 as i8);
            l.v456 = (l.v11 as i32);
            return Some(if ((l.v456 as i64) != 4_i64) { 1173 } else { 1196 });
        }
        1173 => {
            return Some(1174);
        }
        1174 => {
            return Some(match (l.v456 as i64) {
                0_i64 => 1176, /* unrecovered variant at 0x863ca0 */
                1_i64 => 1178, /* unrecovered variant at 0x863ca0 */
                2_i64 => 1180, /* unrecovered variant at 0x863ca0 */
                3_i64 => 1188, /* unrecovered variant at 0x863ca0 */
                5_i64 => 1193, /* unrecovered variant at 0x863ca0 */
                _ => 1195, /* unrecovered default arm at 0x863ca0 */
            });
        }
        1175 => {
            return Some(1176);
        }
        1176 => {
            return Some(1212);
        }
        1177 => {
            return Some(1178);
        }
        1178 => {
            l.v391 = (0_i64 as i128);
            let _ = (((l.v391 as i64).wrapping_add(0_i64)), (l.v11.wrapping_add(1_i64)));
            return Some(1212);
        }
        1179 => {
            return Some(1180);
        }
        1180 => {
            l.v1094 = (l.v11.wrapping_add(8_i64));
            return Some(if (l.v1094 != 0_i64) { 1181 } else { 1185 });
        }
        1181 => {
            return Some(if (l.v1094 == 1_i64) { 1182 } else { 1183 });
        }
        1182 => {
            l.v391 = (0_i64 as i128);
            let _ = (((l.v391 as i64).wrapping_add(0_i64)), (l.v11.wrapping_add(16_i64)));
            return Some(1184);
        }
        1183 => {
            l.v391 = ((l.v11.wrapping_add(16_i64)) as i128);
            return Some(1184);
        }
        1184 => {
            return Some(1186);
        }
        1185 => {
            l.v1129 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v11.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v391 = (_mm_unpackhi_pd(&[(l.v1129 as i64), (l.v1129 as i64)]) as i128);
            let _ = (((l.v391 as i64).wrapping_add(0_i64)), (((l.v391 as i64).wrapping_add(0_i64)).wrapping_add(((l.v1129 as i64).wrapping_add(0_i64)))));
            return Some(1186);
        }
        1186 => {
            return Some(1212);
        }
        1187 => {
            return Some(1188);
        }
        1188 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = (((l.v391 as i64).wrapping_add(0_i64)), sub_a05bb0(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v11.wrapping_add(16_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v11.wrapping_add(24_i64))]); 0_i64 }), 0_i64]));
            l.v1313 = (_mm_and_pd(&[_mm_cmpord_sd(&[(l.v391 as i64), (l.v391 as i64)]), (l.v391 as i64)]) as i128);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 5_i64) { 1189 } else { 1191 });
        }
        1189 => {
            return Some(1148);
        }
        1190 => {
            return Some(1191);
        }
        1191 => {
            return Some(1216);
        }
        1192 => {
            return Some(1193);
        }
        1193 => {
            return Some(1207);
        }
        1194 => {
            return Some(1195);
        }
        1195 => {
            return Some(1196);
        }
        1196 => {
            return Some(1197);
        }
        1197 => {
            return Some(if true { 1198 } else { 1205 });
        }
        1198 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v457 = (l.v11.wrapping_add(24_i64));
            return Some(if (l.v457 != 1_i64) { 1199 } else { 1201 });
        }
        1199 => {
            return Some(1205);
        }
        _ => None,
    }
}

// split-helper 31/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=1200..1240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part30(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1200 => {
            return Some(1201);
        }
        1201 => {
            l.v11 = (l.v11.wrapping_add(16_i64));
            l.v456 = (l.v11 as i32);
            return Some(if ((l.v456 as i64) != 4_i64) { 1202 } else { 1204 });
        }
        1202 => {
            return Some(1174);
        }
        1203 => {
            return Some(1204);
        }
        1204 => {
            return Some(1197);
        }
        1205 => {
            return Some(if (l.v457 != 0_i64) { 1206 } else { 1208 });
        }
        1206 => {
            return Some(1207);
        }
        1207 => {
            l.v391 = (0_i64 as i128);
            return Some(1208);
        }
        1208 => {
            return Some(1211);
        }
        1209 => {
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 5_i64);
            return Some(1210);
        }
        1210 => {
            l.v392 = (0_i64 as i8);
            return Some(1211);
        }
        1211 => {
            return Some(1212);
        }
        1212 => {
            return Some(if ((l.v392 as i64) != 0_i64) { 1213 } else { 1214 });
        }
        1213 => {
            l.v1313 = (_mm_and_pd(&[_mm_cmpord_sd(&[(l.v391 as i64), (l.v391 as i64)]), (l.v391 as i64)]) as i128);
            return Some(1215);
        }
        1214 => {
            l.v391 = (0_i64 as i128);
            l.v1313 = (0_i64 as i128);
            return Some(1215);
        }
        1215 => {
            return Some(1216);
        }
        1216 => {
            l.v393 = (0_i64.wrapping_add(1_i64));
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 1217 } else { 1271 });
        }
        1217 => {
            l.v1235 = (0_i64.wrapping_add(2_i64));
            l.v7 = 0_i64;
            return Some(1218);
        }
        1218 => {
            l.v394 = (l.v393.wrapping_add(360_i64));
            let _ = ((l.v1284.wrapping_add(0_i64)), (l.v393.wrapping_add(626_i64)));
            l.v6 = (3_i64.wrapping_mul((8_i64.wrapping_mul((((l.v1284.wrapping_add(0_i64)) as u32) as i64)))));
            l.v395 = -1_i64;
            return Some(1219);
        }
        1219 => {
            return Some(if (l.v6 == 0_i64) { 1220 } else { 1226 });
        }
        1220 => {
            l.v395 = (l.v1284.wrapping_add(0_i64));
            return Some(1221);
        }
        1221 => {
            return Some(if (l.v1235 == 0_i64) { 1222 } else { 1224 });
        }
        1222 => {
            return Some(1272);
        }
        1223 => {
            return Some(1224);
        }
        1224 => {
            l.v1235 = (l.v1235 as i64).wrapping_sub(1_i64) as i64;
            l.v393 = (l.v393.wrapping_add(((8_i64.wrapping_mul(l.v395)).wrapping_add(632_i64))));
            return Some(1218);
        }
        1225 => {
            return Some(1226);
        }
        1226 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v8 = (l.v394.wrapping_add(24_i64));
            l.v396 = ((l.v394.wrapping_add(16_i64)) as u64);
            l.v397 = (((l.v396 as i64).wrapping_sub(2_i64)) as u64);
            return Some(if ((l.v396 as i64) >= 2_i64) { 1227 } else { 1228 });
        }
        1227 => {
            l.v396 = (2_i64 as u64);
            return Some(1228);
        }
        1228 => {
            l.v9 = ((l.v397 as i64).wrapping_neg());
            l.v398 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v394.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v398 as i64) != 0_i64) { 1229 } else { 1230 });
        }
        1229 => {
            l.v9 = (l.v398 as i64);
            return Some(1230);
        }
        1230 => {
            l.v399 = (((if (l.v9 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v9 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v395 = (l.v395 as i64).wrapping_add(1_i64) as i64;
            l.v6 = (l.v6 as i64).wrapping_sub(24_i64);
            l.v394 = l.v8;
            return Some(if ((l.v399 as i64) == 1_i64) { 1219 } else { 1231 });
        }
        1231 => {
            return Some(if ((l.v399 as i64) != 0_i64) { 1232 } else { 1234 });
        }
        1232 => {
            return Some(1221);
        }
        1233 => {
            return Some(1234);
        }
        1234 => {
            l.v11 = ((32_i64.wrapping_mul(l.v395)).wrapping_add(l.v393));
            l.v391 = (0_i64 as i128);
            l.v400 = (1_i64 as i8);
            l.v401 = (l.v11 as i32);
            return Some(if ((l.v401 as i64) != 4_i64) { 1235 } else { 1258 });
        }
        1235 => {
            return Some(1236);
        }
        1236 => {
            return Some(match (l.v401 as i64) {
                0_i64 => 1238, /* unrecovered variant at 0x863ca0 */
                1_i64 => 1240, /* unrecovered variant at 0x863ca0 */
                2_i64 => 1242, /* unrecovered variant at 0x863ca0 */
                3_i64 => 1250, /* unrecovered variant at 0x863ca0 */
                5_i64 => 1255, /* unrecovered variant at 0x863ca0 */
                _ => 1257, /* unrecovered default arm at 0x863ca0 */
            });
        }
        1237 => {
            return Some(1238);
        }
        1238 => {
            return Some(1274);
        }
        1239 => {
            return Some(1240);
        }
        _ => None,
    }
}

// split-helper 32/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=1240..1280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part31(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1240 => {
            l.v391 = (0_i64 as i128);
            let _ = (((l.v391 as i64).wrapping_add(0_i64)), (l.v11.wrapping_add(1_i64)));
            return Some(1274);
        }
        1241 => {
            return Some(1242);
        }
        1242 => {
            l.v558 = (l.v11.wrapping_add(8_i64));
            return Some(if (l.v558 != 0_i64) { 1243 } else { 1247 });
        }
        1243 => {
            return Some(if (l.v558 == 1_i64) { 1244 } else { 1245 });
        }
        1244 => {
            l.v391 = (0_i64 as i128);
            let _ = (((l.v391 as i64).wrapping_add(0_i64)), (l.v11.wrapping_add(16_i64)));
            return Some(1246);
        }
        1245 => {
            l.v391 = ((l.v11.wrapping_add(16_i64)) as i128);
            return Some(1246);
        }
        1246 => {
            return Some(1248);
        }
        1247 => {
            l.v1091 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v11.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v391 = (_mm_unpackhi_pd(&[(l.v1091 as i64), (l.v1091 as i64)]) as i128);
            let _ = (((l.v391 as i64).wrapping_add(0_i64)), (((l.v391 as i64).wrapping_add(0_i64)).wrapping_add(((l.v1091 as i64).wrapping_add(0_i64)))));
            return Some(1248);
        }
        1248 => {
            return Some(1274);
        }
        1249 => {
            return Some(1250);
        }
        1250 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = (((l.v559 as i64).wrapping_add(0_i64)), sub_a05bb0(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v11.wrapping_add(16_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v11.wrapping_add(24_i64))]); 0_i64 }), 0_i64]));
            let _ = (l.v1284, _mm_and_pd(&[_mm_cmpord_sd(&[(l.v559 as i64), (l.v559 as i64)]), (l.v559 as i64)]));
            l.v391 = (0_i64 as i128);
            l.v1237 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((0_i64.wrapping_add(0_i64)) == 5_i64) { 1251 } else { 1253 });
        }
        1251 => {
            return Some(1278);
        }
        1252 => {
            return Some(1253);
        }
        1253 => {
            return Some(3591);
        }
        1254 => {
            return Some(1255);
        }
        1255 => {
            return Some(1269);
        }
        1256 => {
            return Some(1257);
        }
        1257 => {
            return Some(1258);
        }
        1258 => {
            return Some(1259);
        }
        1259 => {
            return Some(if true { 1260 } else { 1267 });
        }
        1260 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v402 = (l.v11.wrapping_add(24_i64));
            return Some(if (l.v402 != 1_i64) { 1261 } else { 1263 });
        }
        1261 => {
            return Some(1267);
        }
        1262 => {
            return Some(1263);
        }
        1263 => {
            l.v11 = (l.v11.wrapping_add(16_i64));
            l.v401 = (l.v11 as i32);
            return Some(if ((l.v401 as i64) != 4_i64) { 1264 } else { 1266 });
        }
        1264 => {
            return Some(1236);
        }
        1265 => {
            return Some(1266);
        }
        1266 => {
            return Some(1259);
        }
        1267 => {
            return Some(if (l.v402 != 0_i64) { 1268 } else { 1270 });
        }
        1268 => {
            return Some(1269);
        }
        1269 => {
            l.v391 = (0_i64 as i128);
            return Some(1270);
        }
        1270 => {
            return Some(1273);
        }
        1271 => {
            return Some(1272);
        }
        1272 => {
            l.v400 = (0_i64 as i8);
            return Some(1273);
        }
        1273 => {
            return Some(1274);
        }
        1274 => {
            return Some(if ((l.v400 as i64) != 0_i64) { 1275 } else { 1276 });
        }
        1275 => {
            let _ = (l.v1284, _mm_and_pd(&[_mm_cmpord_sd(&[(l.v391 as i64), (l.v391 as i64)]), (l.v391 as i64)]));
            return Some(1277);
        }
        1276 => {
            l.v391 = (0_i64 as i128);
            let _ = (l.v1284, 0_i64);
            return Some(1277);
        }
        1277 => {
            return Some(1278);
        }
        1278 => {
            l.v412 = (0_i64.wrapping_add(1_i64));
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 1279 } else { 1333 });
        }
        1279 => {
            l.v1238 = (0_i64.wrapping_add(2_i64));
            l.v7 = 0_i64;
            return Some(1280);
        }
        _ => None,
    }
}

// split-helper 33/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=1280..1320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part32(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1280 => {
            l.v413 = (l.v412.wrapping_add(360_i64));
            let _ = (((l.v1287 as i64).wrapping_add(0_i64)), (l.v412.wrapping_add(626_i64)));
            l.v6 = (3_i64.wrapping_mul((8_i64.wrapping_mul(((((l.v1287 as i64).wrapping_add(0_i64)) as u32) as i64)))));
            l.v414 = -1_i64;
            return Some(1281);
        }
        1281 => {
            return Some(if (l.v6 == 0_i64) { 1282 } else { 1288 });
        }
        1282 => {
            l.v414 = ((l.v1287 as i64).wrapping_add(0_i64));
            return Some(1283);
        }
        1283 => {
            return Some(if (l.v1238 == 0_i64) { 1284 } else { 1286 });
        }
        1284 => {
            return Some(1334);
        }
        1285 => {
            return Some(1286);
        }
        1286 => {
            l.v1238 = (l.v1238 as i64).wrapping_sub(1_i64) as i64;
            l.v412 = (l.v412.wrapping_add(((8_i64.wrapping_mul(l.v414)).wrapping_add(632_i64))));
            return Some(1280);
        }
        1287 => {
            return Some(1288);
        }
        1288 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v8 = (l.v413.wrapping_add(24_i64));
            l.v415 = ((l.v413.wrapping_add(16_i64)) as u64);
            l.v416 = (((l.v415 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v415 as i64) >= 4_i64) { 1289 } else { 1290 });
        }
        1289 => {
            l.v415 = (4_i64 as u64);
            return Some(1290);
        }
        1290 => {
            l.v9 = ((l.v416 as i64).wrapping_neg());
            l.v417 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v413.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v417 as i64) != 0_i64) { 1291 } else { 1292 });
        }
        1291 => {
            l.v9 = (l.v417 as i64);
            return Some(1292);
        }
        1292 => {
            l.v418 = (((if (l.v9 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v9 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v414 = (l.v414 as i64).wrapping_add(1_i64) as i64;
            l.v6 = (l.v6 as i64).wrapping_sub(24_i64);
            l.v413 = l.v8;
            return Some(if ((l.v418 as i64) == 1_i64) { 1281 } else { 1293 });
        }
        1293 => {
            return Some(if ((l.v418 as i64) != 0_i64) { 1294 } else { 1296 });
        }
        1294 => {
            return Some(1283);
        }
        1295 => {
            return Some(1296);
        }
        1296 => {
            l.v11 = ((32_i64.wrapping_mul(l.v414)).wrapping_add(l.v412));
            l.v391 = (0_i64 as i128);
            l.v419 = (1_i64 as i8);
            l.v420 = (l.v11 as i32);
            return Some(if ((l.v420 as i64) != 4_i64) { 1297 } else { 1320 });
        }
        1297 => {
            return Some(1298);
        }
        1298 => {
            return Some(match (l.v420 as i64) {
                0_i64 => 1300, /* unrecovered variant at 0x863ca0 */
                1_i64 => 1302, /* unrecovered variant at 0x863ca0 */
                2_i64 => 1304, /* unrecovered variant at 0x863ca0 */
                3_i64 => 1312, /* unrecovered variant at 0x863ca0 */
                5_i64 => 1317, /* unrecovered variant at 0x863ca0 */
                _ => 1319, /* unrecovered default arm at 0x863ca0 */
            });
        }
        1299 => {
            return Some(1300);
        }
        1300 => {
            return Some(1336);
        }
        1301 => {
            return Some(1302);
        }
        1302 => {
            l.v391 = (0_i64 as i128);
            let _ = (((l.v391 as i64).wrapping_add(0_i64)), (l.v11.wrapping_add(1_i64)));
            return Some(1336);
        }
        1303 => {
            return Some(1304);
        }
        1304 => {
            l.v560 = (l.v11.wrapping_add(8_i64));
            return Some(if (l.v560 != 0_i64) { 1305 } else { 1309 });
        }
        1305 => {
            return Some(if (l.v560 == 1_i64) { 1306 } else { 1307 });
        }
        1306 => {
            l.v391 = (0_i64 as i128);
            let _ = (((l.v391 as i64).wrapping_add(0_i64)), (l.v11.wrapping_add(16_i64)));
            return Some(1308);
        }
        1307 => {
            l.v391 = ((l.v11.wrapping_add(16_i64)) as i128);
            return Some(1308);
        }
        1308 => {
            return Some(1310);
        }
        1309 => {
            l.v1092 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v11.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v391 = (_mm_unpackhi_pd(&[(l.v1092 as i64), (l.v1092 as i64)]) as i128);
            let _ = (((l.v391 as i64).wrapping_add(0_i64)), (((l.v391 as i64).wrapping_add(0_i64)).wrapping_add(((l.v1092 as i64).wrapping_add(0_i64)))));
            return Some(1310);
        }
        1310 => {
            return Some(1336);
        }
        1311 => {
            return Some(1312);
        }
        1312 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = (((l.v391 as i64).wrapping_add(0_i64)), sub_a05bb0(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v11.wrapping_add(16_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v11.wrapping_add(24_i64))]); 0_i64 }), 0_i64]));
            let _ = ((l.v1237 as i64), ((_mm_cmpord_sd(&[(l.v391 as i64), (l.v391 as i64)]).wrapping_add(0_i64)) & ((l.v391 as i64).wrapping_add(0_i64))));
            return Some(if ((0_i64.wrapping_add(0_i64)) == 5_i64) { 1313 } else { 1315 });
        }
        1313 => {
            return Some(1340);
        }
        1314 => {
            return Some(1315);
        }
        1315 => {
            return Some(3591);
        }
        1316 => {
            return Some(1317);
        }
        1317 => {
            return Some(1331);
        }
        1318 => {
            return Some(1319);
        }
        1319 => {
            return Some(1320);
        }
        _ => None,
    }
}

// split-helper 34/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=1320..1360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part33(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1320 => {
            return Some(1321);
        }
        1321 => {
            return Some(if true { 1322 } else { 1329 });
        }
        1322 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v421 = (l.v11.wrapping_add(24_i64));
            return Some(if (l.v421 != 1_i64) { 1323 } else { 1325 });
        }
        1323 => {
            return Some(1329);
        }
        1324 => {
            return Some(1325);
        }
        1325 => {
            l.v11 = (l.v11.wrapping_add(16_i64));
            l.v420 = (l.v11 as i32);
            return Some(if ((l.v420 as i64) != 4_i64) { 1326 } else { 1328 });
        }
        1326 => {
            return Some(1298);
        }
        1327 => {
            return Some(1328);
        }
        1328 => {
            return Some(1321);
        }
        1329 => {
            return Some(if (l.v421 != 0_i64) { 1330 } else { 1332 });
        }
        1330 => {
            return Some(1331);
        }
        1331 => {
            l.v391 = (0_i64 as i128);
            return Some(1332);
        }
        1332 => {
            return Some(1335);
        }
        1333 => {
            return Some(1334);
        }
        1334 => {
            l.v419 = (0_i64 as i8);
            return Some(1335);
        }
        1335 => {
            return Some(1336);
        }
        1336 => {
            return Some(if ((l.v419 as i64) != 0_i64) { 1337 } else { 1338 });
        }
        1337 => {
            let _ = ((l.v1237 as i64), ((_mm_cmpord_sd(&[(l.v391 as i64), (l.v391 as i64)]).wrapping_add(0_i64)) & ((l.v391 as i64).wrapping_add(0_i64))));
            return Some(1339);
        }
        1338 => {
            l.v391 = (0_i64 as i128);
            l.v1237 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(1339);
        }
        1339 => {
            return Some(1340);
        }
        1340 => {
            l.v422 = (0_i64.wrapping_add(1_i64));
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 1341 } else { 1374 });
        }
        1341 => {
            let _ = (((l.v1287 as i64).wrapping_add(0_i64)), (0_i64.wrapping_add(2_i64)));
            l.v7 = 0_i64;
            return Some(1342);
        }
        1342 => {
            l.v423 = (l.v422.wrapping_add(360_i64));
            let _ = (((l.v1297 as i64).wrapping_add(0_i64)), (l.v422.wrapping_add(626_i64)));
            l.v6 = (3_i64.wrapping_mul((8_i64.wrapping_mul(((((l.v1297 as i64).wrapping_add(0_i64)) as u32) as i64)))));
            l.v424 = -1_i64;
            return Some(1343);
        }
        1343 => {
            return Some(if (l.v6 == 0_i64) { 1344 } else { 1350 });
        }
        1344 => {
            l.v424 = ((l.v1297 as i64).wrapping_add(0_i64));
            return Some(1345);
        }
        1345 => {
            return Some(if (((l.v1287 as i64).wrapping_add(0_i64)) == 0_i64) { 1346 } else { 1348 });
        }
        1346 => {
            return Some(1375);
        }
        1347 => {
            return Some(1348);
        }
        1348 => {
            let _ = ((((l.v1287 as i64).wrapping_add(0_i64)).wrapping_neg()).wrapping_neg());
            l.v422 = (l.v422.wrapping_add(((8_i64.wrapping_mul(l.v424)).wrapping_add(632_i64))));
            return Some(1342);
        }
        1349 => {
            return Some(1350);
        }
        1350 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v8 = (l.v423.wrapping_add(24_i64));
            l.v425 = ((l.v423.wrapping_add(16_i64)) as u64);
            l.v426 = (((l.v425 as i64).wrapping_sub(3_i64)) as u64);
            return Some(if ((l.v425 as i64) >= 3_i64) { 1351 } else { 1352 });
        }
        1351 => {
            l.v425 = (3_i64 as u64);
            return Some(1352);
        }
        1352 => {
            l.v9 = ((l.v426 as i64).wrapping_neg());
            l.v427 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v423.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v427 as i64) != 0_i64) { 1353 } else { 1354 });
        }
        1353 => {
            l.v9 = (l.v427 as i64);
            return Some(1354);
        }
        1354 => {
            l.v428 = (((if (l.v9 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v9 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v424 = (l.v424 as i64).wrapping_add(1_i64) as i64;
            l.v6 = (l.v6 as i64).wrapping_sub(24_i64);
            l.v423 = l.v8;
            return Some(if ((l.v428 as i64) == 1_i64) { 1343 } else { 1355 });
        }
        1355 => {
            return Some(if ((l.v428 as i64) != 0_i64) { 1356 } else { 1358 });
        }
        1356 => {
            return Some(1345);
        }
        1357 => {
            return Some(1358);
        }
        1358 => {
            l.v11 = ((32_i64.wrapping_mul(l.v424)).wrapping_add(l.v422));
            l.v429 = (l.v11 as i32);
            return Some(if ((l.v429 as i64) == 4_i64) { 1359 } else { 1366 });
        }
        1359 => {
            return Some(1360);
        }
        _ => None,
    }
}

// split-helper 35/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=1360..1400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part34(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1360 => {
            return Some(if ((l.v11.wrapping_add(24_i64)) == 1_i64) { 1361 } else { 1365 });
        }
        1361 => {
            l.v11 = (l.v11.wrapping_add(16_i64));
            l.v429 = (l.v11 as i32);
            return Some(if ((l.v429 as i64) != 4_i64) { 1362 } else { 1364 });
        }
        1362 => {
            return Some(1367);
        }
        1363 => {
            return Some(1364);
        }
        1364 => {
            return Some(1360);
        }
        1365 => {
            return Some(1373);
        }
        1366 => {
            return Some(1367);
        }
        1367 => {
            return Some(if ((l.v429 as i64) == 3_i64) { 1368 } else { 1372 });
        }
        1368 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = (((l.v391 as i64).wrapping_add(0_i64)), sub_a05bb0(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v11.wrapping_add(16_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v11.wrapping_add(24_i64))]); 0_i64 }), (0_i64.wrapping_add(0_i64))]));
            return Some(if ((0_i64.wrapping_add(0_i64)) != 5_i64) { 1369 } else { 1371 });
        }
        1369 => {
            return Some(3591);
        }
        1370 => {
            return Some(1371);
        }
        1371 => {
            return Some(1372);
        }
        1372 => {
            return Some(1373);
        }
        1373 => {
            return Some(1374);
        }
        1374 => {
            return Some(1375);
        }
        1375 => {
            l.v430 = (0_i64.wrapping_add(1_i64));
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 1376 } else { 1409 });
        }
        1376 => {
            let _ = (((l.v1287 as i64).wrapping_add(0_i64)), (0_i64.wrapping_add(2_i64)));
            l.v7 = 0_i64;
            return Some(1377);
        }
        1377 => {
            l.v431 = (l.v430.wrapping_add(360_i64));
            let _ = (((l.v1297 as i64).wrapping_add(0_i64)), (l.v430.wrapping_add(626_i64)));
            l.v6 = (3_i64.wrapping_mul((8_i64.wrapping_mul(((((l.v1297 as i64).wrapping_add(0_i64)) as u32) as i64)))));
            l.v9 = -1_i64;
            return Some(1378);
        }
        1378 => {
            return Some(if (l.v6 == 0_i64) { 1379 } else { 1385 });
        }
        1379 => {
            l.v9 = ((l.v1297 as i64).wrapping_add(0_i64));
            return Some(1380);
        }
        1380 => {
            return Some(if (((l.v1287 as i64).wrapping_add(0_i64)) == 0_i64) { 1381 } else { 1383 });
        }
        1381 => {
            return Some(1410);
        }
        1382 => {
            return Some(1383);
        }
        1383 => {
            let _ = ((((l.v1287 as i64).wrapping_add(0_i64)).wrapping_neg()).wrapping_neg());
            l.v430 = (l.v430.wrapping_add(((8_i64.wrapping_mul(l.v9)).wrapping_add(632_i64))));
            return Some(1377);
        }
        1384 => {
            return Some(1385);
        }
        1385 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v8 = (l.v431.wrapping_add(24_i64));
            l.v432 = ((l.v431.wrapping_add(16_i64)) as u64);
            l.v433 = (((l.v432 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v432 as i64) >= 4_i64) { 1386 } else { 1387 });
        }
        1386 => {
            l.v432 = (4_i64 as u64);
            return Some(1387);
        }
        1387 => {
            l.v434 = ((l.v433 as i64).wrapping_neg());
            l.v435 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v431.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v435 as i64) != 0_i64) { 1388 } else { 1389 });
        }
        1388 => {
            l.v434 = (l.v435 as i64);
            return Some(1389);
        }
        1389 => {
            l.v436 = (((if (l.v434 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v434 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v9 = (l.v9 as i64).wrapping_add(1_i64) as i64;
            l.v6 = (l.v6 as i64).wrapping_sub(24_i64);
            l.v431 = l.v8;
            return Some(if ((l.v436 as i64) == 1_i64) { 1378 } else { 1390 });
        }
        1390 => {
            return Some(if ((l.v436 as i64) != 0_i64) { 1391 } else { 1393 });
        }
        1391 => {
            return Some(1380);
        }
        1392 => {
            return Some(1393);
        }
        1393 => {
            l.v9 = (l.v9 as i64).wrapping_mul(32_i64);
            l.v11 = (l.v9.wrapping_add(l.v430));
            l.v437 = (l.v11 as u32);
            return Some(if ((l.v437 as i64) == 4_i64) { 1394 } else { 1401 });
        }
        1394 => {
            return Some(1395);
        }
        1395 => {
            return Some(if ((l.v11.wrapping_add(24_i64)) == 1_i64) { 1396 } else { 1400 });
        }
        1396 => {
            l.v11 = (l.v11.wrapping_add(16_i64));
            l.v437 = (l.v11 as u32);
            return Some(if ((l.v437 as i64) != 4_i64) { 1397 } else { 1399 });
        }
        1397 => {
            return Some(1402);
        }
        1398 => {
            return Some(1399);
        }
        1399 => {
            return Some(1395);
        }
        _ => None,
    }
}

// split-helper 36/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=1400..1440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part35(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1400 => {
            return Some(1408);
        }
        1401 => {
            return Some(1402);
        }
        1402 => {
            return Some(if (((l.v437 as i64) >= 3_i64) && ((l.v437 as i64) != 5_i64)) { 1403 } else { 1407 });
        }
        1403 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = (((l.v391 as i64).wrapping_add(0_i64)), sub_a05bb0(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v11.wrapping_add(16_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v11.wrapping_add(24_i64))]); 0_i64 }), (0_i64.wrapping_add(0_i64))]));
            return Some(if ((0_i64.wrapping_add(0_i64)) != 5_i64) { 1404 } else { 1406 });
        }
        1404 => {
            return Some(3591);
        }
        1405 => {
            return Some(1406);
        }
        1406 => {
            return Some(1407);
        }
        1407 => {
            return Some(1408);
        }
        1408 => {
            return Some(1409);
        }
        1409 => {
            return Some(1410);
        }
        1410 => {
            l.v438 = (0_i64.wrapping_add(1_i64));
            return Some(if ((0_i64.wrapping_add(1_i64)) == 0_i64) { 1411 } else { 1413 });
        }
        1411 => {
            return Some(1438);
        }
        1412 => {
            return Some(1413);
        }
        1413 => {
            let _ = (((l.v1287 as i64).wrapping_add(0_i64)), (0_i64.wrapping_add(2_i64)));
            l.v7 = 0_i64;
            return Some(1414);
        }
        1414 => {
            l.v439 = (l.v438.wrapping_add(360_i64));
            let _ = (((l.v1297 as i64).wrapping_add(0_i64)), (l.v438.wrapping_add(626_i64)));
            l.v6 = (3_i64.wrapping_mul((8_i64.wrapping_mul(((((l.v1297 as i64).wrapping_add(0_i64)) as u32) as i64)))));
            l.v9 = -1_i64;
            return Some(1415);
        }
        1415 => {
            return Some(if (l.v6 == 0_i64) { 1416 } else { 1422 });
        }
        1416 => {
            l.v9 = ((l.v1297 as i64).wrapping_add(0_i64));
            return Some(1417);
        }
        1417 => {
            return Some(if (((l.v1287 as i64).wrapping_add(0_i64)) == 0_i64) { 1418 } else { 1420 });
        }
        1418 => {
            return Some(1438);
        }
        1419 => {
            return Some(1420);
        }
        1420 => {
            let _ = ((((l.v1287 as i64).wrapping_add(0_i64)).wrapping_neg()).wrapping_neg());
            l.v438 = (l.v438.wrapping_add(((8_i64.wrapping_mul(l.v9)).wrapping_add(632_i64))));
            return Some(1414);
        }
        1421 => {
            return Some(1422);
        }
        1422 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v8 = (l.v439.wrapping_add(24_i64));
            l.v440 = ((l.v439.wrapping_add(16_i64)) as u64);
            l.v441 = (((l.v440 as i64).wrapping_sub(2_i64)) as u64);
            return Some(if ((l.v440 as i64) >= 2_i64) { 1423 } else { 1424 });
        }
        1423 => {
            l.v440 = (2_i64 as u64);
            return Some(1424);
        }
        1424 => {
            l.v442 = ((l.v441 as i64).wrapping_neg());
            l.v443 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v439.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v443 as i64) != 0_i64) { 1425 } else { 1426 });
        }
        1425 => {
            l.v442 = (l.v443 as i64);
            return Some(1426);
        }
        1426 => {
            l.v444 = (((if (l.v442 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v442 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v9 = (l.v9 as i64).wrapping_add(1_i64) as i64;
            l.v6 = (l.v6 as i64).wrapping_sub(24_i64);
            l.v439 = l.v8;
            return Some(if ((l.v444 as i64) == 1_i64) { 1415 } else { 1427 });
        }
        1427 => {
            return Some(if ((l.v444 as i64) != 0_i64) { 1428 } else { 1430 });
        }
        1428 => {
            return Some(1417);
        }
        1429 => {
            return Some(1430);
        }
        1430 => {
            l.v9 = (l.v9 as i64).wrapping_mul(32_i64);
            l.v11 = (l.v9.wrapping_add(l.v438));
            l.v445 = (l.v11 as u32);
            return Some(if ((l.v445 as i64) == 4_i64) { 1431 } else { 3580 });
        }
        1431 => {
            return Some(1432);
        }
        1432 => {
            return Some(if ((l.v11.wrapping_add(24_i64)) == 1_i64) { 1433 } else { 1437 });
        }
        1433 => {
            l.v11 = (l.v11.wrapping_add(16_i64));
            l.v445 = (l.v11 as u32);
            return Some(if ((l.v445 as i64) != 4_i64) { 1434 } else { 1436 });
        }
        1434 => {
            return Some(3581);
        }
        1435 => {
            return Some(1436);
        }
        1436 => {
            return Some(1432);
        }
        1437 => {
            return Some(1438);
        }
        1438 => {
            l.v446 = (0_i64.wrapping_add(1_i64));
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 1439 } else { 1493 });
        }
        1439 => {
            let _ = (((l.v1287 as i64).wrapping_add(0_i64)), (0_i64.wrapping_add(2_i64)));
            l.v7 = 0_i64;
            return Some(1440);
        }
        _ => None,
    }
}

// split-helper 37/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=1440..1480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part36(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1440 => {
            l.v447 = (l.v446.wrapping_add(360_i64));
            let _ = (((l.v1297 as i64).wrapping_add(0_i64)), (l.v446.wrapping_add(626_i64)));
            l.v6 = (3_i64.wrapping_mul((8_i64.wrapping_mul(((((l.v1297 as i64).wrapping_add(0_i64)) as u32) as i64)))));
            l.v448 = -1_i64;
            return Some(1441);
        }
        1441 => {
            return Some(if (l.v6 == 0_i64) { 1442 } else { 1448 });
        }
        1442 => {
            l.v448 = ((l.v1297 as i64).wrapping_add(0_i64));
            return Some(1443);
        }
        1443 => {
            return Some(if (((l.v1287 as i64).wrapping_add(0_i64)) == 0_i64) { 1444 } else { 1446 });
        }
        1444 => {
            return Some(1494);
        }
        1445 => {
            return Some(1446);
        }
        1446 => {
            let _ = ((((l.v1287 as i64).wrapping_add(0_i64)).wrapping_neg()).wrapping_neg());
            l.v446 = (l.v446.wrapping_add(((8_i64.wrapping_mul(l.v448)).wrapping_add(632_i64))));
            return Some(1440);
        }
        1447 => {
            return Some(1448);
        }
        1448 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v8 = (l.v447.wrapping_add(24_i64));
            l.v449 = ((l.v447.wrapping_add(16_i64)) as u64);
            l.v450 = (((l.v449 as i64).wrapping_sub(5_i64)) as u64);
            return Some(if ((l.v449 as i64) >= 5_i64) { 1449 } else { 1450 });
        }
        1449 => {
            l.v449 = (5_i64 as u64);
            return Some(1450);
        }
        1450 => {
            l.v9 = ((l.v450 as i64).wrapping_neg());
            l.v451 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v447.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v451 as i64) != 0_i64) { 1451 } else { 1452 });
        }
        1451 => {
            l.v9 = (l.v451 as i64);
            return Some(1452);
        }
        1452 => {
            l.v452 = (((if (l.v9 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v9 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v448 = (l.v448 as i64).wrapping_add(1_i64) as i64;
            l.v6 = (l.v6 as i64).wrapping_sub(24_i64);
            l.v447 = l.v8;
            return Some(if ((l.v452 as i64) == 1_i64) { 1441 } else { 1453 });
        }
        1453 => {
            return Some(if ((l.v452 as i64) != 0_i64) { 1454 } else { 1456 });
        }
        1454 => {
            return Some(1443);
        }
        1455 => {
            return Some(1456);
        }
        1456 => {
            l.v11 = ((32_i64.wrapping_mul(l.v448)).wrapping_add(l.v446));
            l.v391 = (0_i64 as i128);
            l.v453 = (1_i64 as i8);
            l.v454 = (l.v11 as i32);
            return Some(if ((l.v454 as i64) != 4_i64) { 1457 } else { 1480 });
        }
        1457 => {
            return Some(1458);
        }
        1458 => {
            return Some(match (l.v454 as i64) {
                0_i64 => 1460, /* unrecovered variant at 0x863ca0 */
                1_i64 => 1462, /* unrecovered variant at 0x863ca0 */
                2_i64 => 1464, /* unrecovered variant at 0x863ca0 */
                3_i64 => 1472, /* unrecovered variant at 0x863ca0 */
                5_i64 => 1477, /* unrecovered variant at 0x863ca0 */
                _ => 1479, /* unrecovered default arm at 0x863ca0 */
            });
        }
        1459 => {
            return Some(1460);
        }
        1460 => {
            return Some(1496);
        }
        1461 => {
            return Some(1462);
        }
        1462 => {
            l.v391 = (0_i64 as i128);
            let _ = (((l.v391 as i64).wrapping_add(0_i64)), (l.v11.wrapping_add(1_i64)));
            return Some(1496);
        }
        1463 => {
            return Some(1464);
        }
        1464 => {
            l.v561 = (l.v11.wrapping_add(8_i64));
            return Some(if (l.v561 != 0_i64) { 1465 } else { 1469 });
        }
        1465 => {
            return Some(if (l.v561 == 1_i64) { 1466 } else { 1467 });
        }
        1466 => {
            l.v391 = (0_i64 as i128);
            let _ = (((l.v391 as i64).wrapping_add(0_i64)), (l.v11.wrapping_add(16_i64)));
            return Some(1468);
        }
        1467 => {
            l.v391 = ((l.v11.wrapping_add(16_i64)) as i128);
            return Some(1468);
        }
        1468 => {
            return Some(1470);
        }
        1469 => {
            l.v1093 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v11.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v391 = (_mm_unpackhi_pd(&[(l.v1093 as i64), (l.v1093 as i64)]) as i128);
            let _ = (((l.v391 as i64).wrapping_add(0_i64)), (((l.v391 as i64).wrapping_add(0_i64)).wrapping_add(((l.v1093 as i64).wrapping_add(0_i64)))));
            return Some(1470);
        }
        1470 => {
            return Some(1496);
        }
        1471 => {
            return Some(1472);
        }
        1472 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = (((l.v391 as i64).wrapping_add(0_i64)), sub_a05bb0(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v11.wrapping_add(16_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v11.wrapping_add(24_i64))]); 0_i64 }), 0_i64]));
            l.v1287 = (_mm_and_pd(&[_mm_cmpord_sd(&[(l.v391 as i64), (l.v391 as i64)]), (l.v391 as i64)]) as i128);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 5_i64) { 1473 } else { 1475 });
        }
        1473 => {
            return Some(3578);
        }
        1474 => {
            return Some(1475);
        }
        1475 => {
            return Some(1500);
        }
        1476 => {
            return Some(1477);
        }
        1477 => {
            return Some(1491);
        }
        1478 => {
            return Some(1479);
        }
        1479 => {
            return Some(1480);
        }
        _ => None,
    }
}

// split-helper 38/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=1480..1520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part37(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1480 => {
            return Some(1481);
        }
        1481 => {
            return Some(if true { 1482 } else { 1489 });
        }
        1482 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v455 = (l.v11.wrapping_add(24_i64));
            return Some(if (l.v455 != 1_i64) { 1483 } else { 1485 });
        }
        1483 => {
            return Some(1489);
        }
        1484 => {
            return Some(1485);
        }
        1485 => {
            l.v11 = (l.v11.wrapping_add(16_i64));
            l.v454 = (l.v11 as i32);
            return Some(if ((l.v454 as i64) != 4_i64) { 1486 } else { 1488 });
        }
        1486 => {
            return Some(1458);
        }
        1487 => {
            return Some(1488);
        }
        1488 => {
            return Some(1481);
        }
        1489 => {
            return Some(if (l.v455 != 0_i64) { 1490 } else { 1492 });
        }
        1490 => {
            return Some(1491);
        }
        1491 => {
            l.v391 = (0_i64 as i128);
            return Some(1492);
        }
        1492 => {
            return Some(1495);
        }
        1493 => {
            return Some(1494);
        }
        1494 => {
            l.v453 = (0_i64 as i8);
            return Some(1495);
        }
        1495 => {
            return Some(1496);
        }
        1496 => {
            return Some(if ((l.v453 as i64) != 0_i64) { 1497 } else { 1498 });
        }
        1497 => {
            l.v1287 = (_mm_and_pd(&[_mm_cmpord_sd(&[(l.v391 as i64), (l.v391 as i64)]), (l.v391 as i64)]) as i128);
            return Some(1499);
        }
        1498 => {
            l.v391 = (0_i64 as i128);
            l.v1287 = (0_i64 as i128);
            return Some(1499);
        }
        1499 => {
            return Some(1500);
        }
        1500 => {
            l.v11 = (0_i64.wrapping_add(1_i64));
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 1501 } else { 3577 });
        }
        1501 => {
            let _ = (((l.v1297 as i64).wrapping_add(0_i64)), (0_i64.wrapping_add(2_i64)));
            l.v7 = 0_i64;
            return Some(1502);
        }
        1502 => {
            l.v521 = (l.v11.wrapping_add(360_i64));
            l.v1204 = (l.v11.wrapping_add(626_i64));
            l.v6 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v1204))));
            l.v522 = -1_i64;
            return Some(1503);
        }
        1503 => {
            return Some(if (l.v6 == 0_i64) { 1504 } else { 1510 });
        }
        1504 => {
            l.v522 = l.v1204;
            return Some(1505);
        }
        1505 => {
            return Some(if (((l.v1297 as i64).wrapping_add(0_i64)) == 0_i64) { 1506 } else { 1508 });
        }
        1506 => {
            return Some(3578);
        }
        1507 => {
            return Some(1508);
        }
        1508 => {
            let _ = ((((l.v1297 as i64).wrapping_add(0_i64)).wrapping_neg()).wrapping_neg());
            l.v11 = (l.v11.wrapping_add(((8_i64.wrapping_mul(l.v522)).wrapping_add(632_i64))));
            return Some(1502);
        }
        1509 => {
            return Some(1510);
        }
        1510 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v8 = (l.v521.wrapping_add(24_i64));
            l.v523 = ((l.v521.wrapping_add(16_i64)) as u64);
            l.v524 = (((l.v523 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v523 as i64) >= 4_i64) { 1511 } else { 1512 });
        }
        1511 => {
            l.v523 = (4_i64 as u64);
            return Some(1512);
        }
        1512 => {
            l.v9 = ((l.v524 as i64).wrapping_neg());
            l.v525 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v521.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v525 as i64) != 0_i64) { 1513 } else { 1514 });
        }
        1513 => {
            l.v9 = (l.v525 as i64);
            return Some(1514);
        }
        1514 => {
            l.v526 = (((if (l.v9 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v9 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v522 = (l.v522 as i64).wrapping_add(1_i64) as i64;
            l.v6 = (l.v6 as i64).wrapping_sub(24_i64);
            l.v521 = l.v8;
            return Some(if ((l.v526 as i64) == 1_i64) { 1503 } else { 1515 });
        }
        1515 => {
            return Some(if ((l.v526 as i64) != 0_i64) { 1516 } else { 1518 });
        }
        1516 => {
            return Some(1505);
        }
        1517 => {
            return Some(1518);
        }
        1518 => {
            l.v11 = (l.v11 as i64).wrapping_add((32_i64.wrapping_mul(l.v522)));
            l.v391 = (0_i64 as i128);
            l.v410 = (1_i64 as i8);
            l.v527 = (l.v11 as i32);
            return Some(if ((l.v527 as i64) == 4_i64) { 1519 } else { 1532 });
        }
        1519 => {
            return Some(1520);
        }
        _ => None,
    }
}

// split-helper 39/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=1520..1560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part38(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1520 => {
            return Some(if true { 1521 } else { 1528 });
        }
        1521 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v528 = (l.v11.wrapping_add(24_i64));
            return Some(if (l.v528 != 1_i64) { 1522 } else { 1524 });
        }
        1522 => {
            return Some(1528);
        }
        1523 => {
            return Some(1524);
        }
        1524 => {
            l.v11 = (l.v11.wrapping_add(16_i64));
            l.v527 = (l.v11 as i32);
            return Some(if ((l.v527 as i64) != 4_i64) { 1525 } else { 1527 });
        }
        1525 => {
            return Some(1533);
        }
        1526 => {
            return Some(1527);
        }
        1527 => {
            return Some(1520);
        }
        1528 => {
            return Some(if (l.v528 != 0_i64) { 1529 } else { 1531 });
        }
        1529 => {
            return Some(1530);
        }
        1530 => {
            l.v391 = (0_i64 as i128);
            return Some(1531);
        }
        1531 => {
            return Some(1552);
        }
        1532 => {
            return Some(1533);
        }
        1533 => {
            return Some(match (l.v527 as i64) {
                0_i64 => 1535, /* unrecovered variant at 0x863ca0 */
                1_i64 => 1537, /* unrecovered variant at 0x863ca0 */
                2_i64 => 1539, /* unrecovered variant at 0x863ca0 */
                3_i64 => 1547, /* unrecovered variant at 0x863ca0 */
                5_i64 => 1549, /* unrecovered variant at 0x863ca0 */
                _ => 1551, /* unrecovered default arm at 0x863ca0 */
            });
        }
        1534 => {
            return Some(1535);
        }
        1535 => {
            return Some(1551);
        }
        1536 => {
            return Some(1537);
        }
        1537 => {
            l.v391 = (0_i64 as i128);
            let _ = (((l.v391 as i64).wrapping_add(0_i64)), (l.v11.wrapping_add(1_i64)));
            return Some(1551);
        }
        1538 => {
            return Some(1539);
        }
        1539 => {
            l.v562 = (l.v11.wrapping_add(8_i64));
            return Some(if (l.v562 != 0_i64) { 1540 } else { 1544 });
        }
        1540 => {
            return Some(if (l.v562 == 1_i64) { 1541 } else { 1542 });
        }
        1541 => {
            l.v391 = (0_i64 as i128);
            let _ = (((l.v391 as i64).wrapping_add(0_i64)), (l.v11.wrapping_add(16_i64)));
            return Some(1543);
        }
        1542 => {
            l.v391 = ((l.v11.wrapping_add(16_i64)) as i128);
            return Some(1543);
        }
        1543 => {
            return Some(1545);
        }
        1544 => {
            l.v1095 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v11.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v391 = (_mm_unpackhi_pd(&[(l.v1095 as i64), (l.v1095 as i64)]) as i128);
            let _ = (((l.v391 as i64).wrapping_add(0_i64)), (((l.v391 as i64).wrapping_add(0_i64)).wrapping_add(((l.v1095 as i64).wrapping_add(0_i64)))));
            return Some(1545);
        }
        1545 => {
            return Some(1551);
        }
        1546 => {
            return Some(1547);
        }
        1547 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = (((l.v391 as i64).wrapping_add(0_i64)), sub_a05bb0(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v11.wrapping_add(16_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v11.wrapping_add(24_i64))]); 0_i64 }), 0_i64]));
            return Some(1551);
        }
        1548 => {
            return Some(1549);
        }
        1549 => {
            return Some(1530);
        }
        1550 => {
            return Some(1551);
        }
        1551 => {
            return Some(1552);
        }
        1552 => {
            return Some(1553);
        }
        1553 => {
            return Some(if ((l.v410 as i64) != 0_i64) { 1554 } else { 1555 });
        }
        1554 => {
            l.v1297 = (_mm_and_pd(&[_mm_cmpord_sd(&[(l.v391 as i64), (l.v391 as i64)]), (l.v391 as i64)]) as i128);
            return Some(1556);
        }
        1555 => {
            l.v1297 = (0_i64 as i128);
            return Some(1556);
        }
        1556 => {
            return Some(match ((l.v1292 as i64).wrapping_add(0_i64)) {
                0_i64 => 1558, /* unrecovered variant at 0x863ca0 */
                1_i64 => 1560, /* unrecovered variant at 0x863ca0 */
                2_i64 => 1565, /* unrecovered variant at 0x863ca0 */
                3_i64 => 1576, /* unrecovered variant at 0x863ca0 */
                _ => 1581, /* unrecovered default arm at 0x863ca0 */
            });
        }
        1557 => {
            return Some(1558);
        }
        1558 => {
            return Some(1713);
        }
        1559 => {
            return Some(1560);
        }
        _ => None,
    }
}

// split-helper 40/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=1560..1600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part39(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaf5da = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1560 => {
            return Some(if (((l.v1292 as i64).wrapping_add(1_i64)) == 0_i64) { 1561 } else { 1563 });
        }
        1561 => {
            return Some(1713);
        }
        1562 => {
            return Some(1563);
        }
        1563 => {
            return Some(1582);
        }
        1564 => {
            return Some(1565);
        }
        1565 => {
            return Some(if (((l.v1292 as i64).wrapping_add(1_i64)) != 0_i64) { 1566 } else { 1570 });
        }
        1566 => {
            return Some(if (((l.v1292 as i64).wrapping_add(2_i64)) == 1_i64) { 1567 } else { 1568 });
        }
        1567 => {
            l.v411 = ((l.v1293 as i64) as f64);
            return Some(1569);
        }
        1568 => {
            l.v411 = ((l.v1293 as i64) as f64);
            return Some(1569);
        }
        1569 => {
            return Some(1571);
        }
        1570 => {
            l.v458 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v1293 as i64), 0_i64]), 0_i64]) as i128);
            l.v411 = (((_mm_unpackhi_pd(&[(l.v458 as i64), (l.v458 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v458 as i64).wrapping_add(0_i64)))) as f64);
            return Some(1571);
        }
        1571 => {
            return Some(if ((l.v411 as i64) != ((0.0_f64).to_bits() as i64)) { 1572 } else { 1574 });
        }
        1572 => {
            return Some(1582);
        }
        1573 => {
            return Some(1574);
        }
        1574 => {
            return Some(1713);
        }
        1575 => {
            return Some(1576);
        }
        1576 => {
            return Some(if (((l.v1293 as i64).wrapping_add(1_i64)) == 0_i64) { 1577 } else { 1579 });
        }
        1577 => {
            return Some(1713);
        }
        1578 => {
            return Some(1579);
        }
        1579 => {
            return Some(1582);
        }
        1580 => {
            return Some(1581);
        }
        1581 => {
            return Some(1582);
        }
        1582 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            l.v459 = malloc(&[0_i64]);
            return Some(if (l.v459 == 0_i64) { 1583 } else { 1585 });
        }
        1583 => {
            return Some(2103);
        }
        1584 => {
            return Some(1585);
        }
        1585 => {
            l.v7 = l.v459;
            let _ = (l.v459, 1835365481_i64);
            l.v460 = malloc(&[0_i64]);
            return Some(if (l.v460 == 0_i64) { 1586 } else { 1588 });
        }
        1586 => {
            return Some(3260);
        }
        1587 => {
            return Some(1588);
        }
        1588 => {
            let _ = (l.v460, 8318822973795824235_i64);
            let _ = ((((l.v1278.wrapping_add(0_i64)) as u8) as i64), 3_i64);
            let _ = ((l.v1278.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v1278.wrapping_add(2_i64)), l.v460);
            let _ = ((l.v1278.wrapping_add(3_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 4_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v7);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 4_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = sub_eaf5da(&[0_i64, 0_i64, 0_i64]);
            l.v461 = malloc(&[0_i64]);
            return Some(if (l.v461 == 0_i64) { 1589 } else { 1591 });
        }
        1589 => {
            return Some(3261);
        }
        1590 => {
            return Some(1591);
        }
        1591 => {
            l.v8 = l.v461;
            let _ = (l.v461, 8104636957804424294_i64);
            let _ = ((l.v461.wrapping_add(8_i64)), 101_i64);
            l.v462 = malloc(&[0_i64]);
            return Some(if (l.v462 == 0_i64) { 1592 } else { 1594 });
        }
        1592 => {
            return Some(3237);
        }
        1593 => {
            return Some(1594);
        }
        1594 => {
            let _ = ((l.v462.wrapping_add(2_i64)), 25955_i64);
            let _ = (l.v462, 1920298867_i64);
            let _ = ((((l.v1278.wrapping_add(0_i64)) as u8) as i64), 3_i64);
            let _ = ((l.v1278.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v1278.wrapping_add(2_i64)), l.v462);
            let _ = ((l.v1278.wrapping_add(3_i64)), 0_i64);
            l.v463 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) == 0_i64) { 1595 } else { 1598 });
        }
        1595 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 9_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v8);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 9_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), 0_i64);
            l.v472 = 4_i64;
            l.v473 = 0_i64;
            return Some(1596);
        }
        1596 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(l.v472)), l.v473);
            let _ = sub_eaf5da(&[0_i64, 0_i64, 0_i64]);
            return Some(1620);
        }
        1597 => {
            return Some(1598);
        }
        1598 => {
            l.v1199 = (0_i64.wrapping_add(1_i64));
            l.v9 = 0_i64;
            return Some(1600);
        }
        1599 => {
            return Some(1600);
        }
        _ => None,
    }
}

// split-helper 41/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=1600..1640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part40(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ed176d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1600 => {
            return Some(1601);
        }
        1601 => {
            l.v464 = (l.v463.wrapping_add(360_i64));
            let _ = (((l.v1270 as i64).wrapping_add(0_i64)), l.v463);
            l.v1281 = (l.v463.wrapping_add(626_i64));
            l.v6 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v1281))));
            l.v465 = -1_i64;
            return Some(1602);
        }
        1602 => {
            return Some(if (l.v6 == 0_i64) { 1603 } else { 1609 });
        }
        1603 => {
            l.v465 = l.v1281;
            return Some(1604);
        }
        1604 => {
            return Some(if (l.v1199 == 0_i64) { 1605 } else { 1607 });
        }
        1605 => {
            let _ = ((l.ptr.wrapping_add(2_i64)), ((l.v1270 as i64).wrapping_add(0_i64)));
            let _ = (((l.ptr.wrapping_add(3_i64)).wrapping_add(0_i64)), l.v465);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 9_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v8);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 9_i64);
            l.v472 = 3_i64;
            l.v473 = 0_i64;
            return Some(1596);
        }
        1606 => {
            return Some(1607);
        }
        1607 => {
            l.v1199 = (l.v1199 as i64).wrapping_sub(1_i64) as i64;
            l.v463 = (((l.v1270 as i64).wrapping_add(0_i64)).wrapping_add(((8_i64.wrapping_mul(l.v465)).wrapping_add(632_i64))));
            return Some(1601);
        }
        1608 => {
            return Some(1609);
        }
        1609 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v7 = (l.v464.wrapping_add(24_i64));
            l.v466 = ((l.v464.wrapping_add(16_i64)) as u64);
            l.v467 = (((l.v466 as i64).wrapping_sub(9_i64)) as u64);
            return Some(if ((l.v466 as i64) >= 9_i64) { 1610 } else { 1611 });
        }
        1610 => {
            l.v466 = (9_i64 as u64);
            return Some(1611);
        }
        1611 => {
            l.v11 = ((l.v467 as i64).wrapping_neg());
            l.v468 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v464.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v468 as i64) != 0_i64) { 1612 } else { 1613 });
        }
        1612 => {
            l.v11 = (l.v468 as i64);
            return Some(1613);
        }
        1613 => {
            l.v469 = (((if (l.v11 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v11 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v465 = (l.v465 as i64).wrapping_add(1_i64) as i64;
            l.v6 = (l.v6 as i64).wrapping_sub(24_i64);
            l.v464 = l.v7;
            return Some(if ((l.v469 as i64) == 1_i64) { 1602 } else { 1614 });
        }
        1614 => {
            return Some(if ((l.v469 as i64) != 0_i64) { 1615 } else { 1617 });
        }
        1615 => {
            return Some(1604);
        }
        1616 => {
            return Some(1617);
        }
        1617 => {
            l.v6 = ((l.v1270 as i64).wrapping_add(0_i64));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), ((l.v1270 as i64).wrapping_add(0_i64)));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v1199);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v465);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            l.v470 = (32_i64.wrapping_mul(l.v465));
            l.v471 = ((l.v6.wrapping_add(l.v470)) as i128);
            let _ = ((l.s2.wrapping_add(16_i64)), (l.v6.wrapping_add((l.v470.wrapping_add(16_i64)))));
            let _ = (l.s2, (l.v471 as i64));
            let _ = qmemcpy(&[(l.v6.wrapping_add(l.v470)), l.v1278, 32_i64]);
            return Some(if ((l.s2.wrapping_add(0_i64)) != 255_i64) { 1618 } else { 1619 });
        }
        1618 => {
            let _ = sub_cd6a26(&[0_i64]);
            return Some(1619);
        }
        1619 => {
            return Some(1620);
        }
        1620 => {
            l.v474 = malloc(&[0_i64]);
            return Some(if (l.v474 == 0_i64) { 1621 } else { 1623 });
        }
        1621 => {
            return Some(3237);
        }
        1622 => {
            return Some(1623);
        }
        1623 => {
            l.v8 = l.v474;
            let _ = ((l.v474.wrapping_add(2_i64)), 29806_i64);
            let _ = (l.v474, 1970236769_i64);
            let _ = sub_ed176d(&[0_i64, 0_i64]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 1624 } else { 1625 });
        }
        1624 => {
            let _ = (l.s2, ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(1625);
        }
        1625 => {
            let _ = qmemcpy(&[l.v1278, l.ptr, 32_i64]);
            l.v475 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 1626 } else { 1649 });
        }
        1626 => {
            let _ = (((l.v1270 as i64).wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            l.v9 = 0_i64;
            return Some(1627);
        }
        1627 => {
            return Some(if (2_i64 != 0_i64) { 1628 } else { 1648 });
        }
        1628 => {
            l.v476 = (l.v475.wrapping_add(360_i64));
            l.v1200 = l.v475;
            l.v1281 = (l.v475.wrapping_add(626_i64));
            l.v6 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v1281))));
            l.v7 = -1_i64;
            return Some(1629);
        }
        1629 => {
            return Some(if (l.v6 == 0_i64) { 1630 } else { 1632 });
        }
        1630 => {
            l.v7 = l.v1281;
            return Some(1643);
        }
        1631 => {
            return Some(1632);
        }
        1632 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v11 = (l.v476.wrapping_add(24_i64));
            l.v477 = ((l.v476.wrapping_add(16_i64)) as u64);
            l.v478 = (((l.v477 as i64).wrapping_sub(6_i64)) as u64);
            return Some(if ((l.v477 as i64) >= 6_i64) { 1633 } else { 1634 });
        }
        1633 => {
            l.v477 = (6_i64 as u64);
            return Some(1634);
        }
        1634 => {
            l.v479 = ((l.v478 as i64).wrapping_neg());
            l.v480 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v476.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v480 as i64) != 0_i64) { 1635 } else { 1636 });
        }
        1635 => {
            l.v479 = (l.v480 as i64);
            return Some(1636);
        }
        1636 => {
            l.v481 = (((if (l.v479 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v479 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v7 = (l.v7 as i64).wrapping_add(1_i64) as i64;
            l.v6 = (l.v6 as i64).wrapping_sub(24_i64);
            l.v476 = l.v11;
            return Some(if ((l.v481 as i64) == 1_i64) { 1629 } else { 1637 });
        }
        1637 => {
            return Some(if ((l.v481 as i64) == 0_i64) { 1638 } else { 1642 });
        }
        1638 => {
            l.v6 = l.v1200;
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v1200);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), ((l.v1270 as i64).wrapping_add(0_i64)));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v7);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            l.v7 = (l.v7 as i64).wrapping_mul(32_i64);
            l.v482 = ((l.v1200.wrapping_add(l.v7)) as i128);
            let _ = ((l.s2.wrapping_add(16_i64)), (l.v1200.wrapping_add((l.v7.wrapping_add(16_i64)))));
            let _ = (l.s2, (l.v482 as i64));
            let _ = qmemcpy(&[(l.v1200.wrapping_add(l.v7)), l.v1278, 32_i64]);
            return Some(if ((l.s2.wrapping_add(0_i64)) != 255_i64) { 1639 } else { 1640 });
        }
        1639 => {
            let _ = sub_cd6a26(&[0_i64]);
            return Some(1640);
        }
        _ => None,
    }
}

// split-helper 42/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=1640..1680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part41(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaf5da = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1640 => {
            return Some(1651);
        }
        1641 => {
            return Some(1642);
        }
        1642 => {
            return Some(1643);
        }
        1643 => {
            return Some(if (((l.v1270 as i64).wrapping_add(0_i64)) != 0_i64) { 1644 } else { 1646 });
        }
        1644 => {
            let _ = ((((l.v1270 as i64).wrapping_add(0_i64)).wrapping_neg()).wrapping_neg());
            l.v475 = (l.v1200.wrapping_add(((8_i64.wrapping_mul(l.v7)).wrapping_add(632_i64))));
            return Some(1627);
        }
        1645 => {
            return Some(1646);
        }
        1646 => {
            return Some(1648);
        }
        1647 => {
            return Some(1627);
        }
        1648 => {
            let _ = ((l.ptr.wrapping_add(2_i64)), l.v1200);
            let _ = (((l.ptr.wrapping_add(3_i64)).wrapping_add(0_i64)), l.v7);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v8);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 6_i64);
            l.v484 = 0_i64;
            l.v483 = 3_i64;
            return Some(1650);
        }
        1649 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v8);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), 0_i64);
            l.v483 = 4_i64;
            l.v484 = 0_i64;
            return Some(1650);
        }
        1650 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(l.v483)), l.v484);
            let _ = sub_eaf5da(&[0_i64, 0_i64, 0_i64]);
            return Some(1651);
        }
        1651 => {
            l.v485 = malloc(&[0_i64]);
            return Some(if (l.v485 == 0_i64) { 1652 } else { 1654 });
        }
        1652 => {
            return Some(3263);
        }
        1653 => {
            return Some(1654);
        }
        1654 => {
            l.v8 = l.v485;
            let _ = qmemcpy(&[l.v485, ("item_context".as_ptr() as i64), 12_i64]);
            l.v486 = malloc(&[0_i64]);
            return Some(if (l.v486 == 0_i64) { 1655 } else { 1657 });
        }
        1655 => {
            return Some(3260);
        }
        1656 => {
            return Some(1657);
        }
        1657 => {
            let _ = (l.v486, 8746391181324018023_i64);
            let _ = ((((l.v1278.wrapping_add(0_i64)) as u8) as i64), 3_i64);
            let _ = ((l.v1278.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v1278.wrapping_add(2_i64)), l.v486);
            let _ = ((l.v1278.wrapping_add(3_i64)), 0_i64);
            l.v487 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 1658 } else { 1681 });
        }
        1658 => {
            let _ = (((l.v1270 as i64).wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            l.v9 = 0_i64;
            return Some(1659);
        }
        1659 => {
            return Some(if (2_i64 != 0_i64) { 1660 } else { 1680 });
        }
        1660 => {
            l.v488 = (l.v487.wrapping_add(360_i64));
            l.v1201 = l.v487;
            l.v1281 = (l.v487.wrapping_add(626_i64));
            l.v6 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v1281))));
            l.v7 = -1_i64;
            return Some(1661);
        }
        1661 => {
            return Some(if (l.v6 == 0_i64) { 1662 } else { 1664 });
        }
        1662 => {
            l.v7 = l.v1281;
            return Some(1675);
        }
        1663 => {
            return Some(1664);
        }
        1664 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v11 = (l.v488.wrapping_add(24_i64));
            l.v489 = ((l.v488.wrapping_add(16_i64)) as u64);
            l.v490 = (((l.v489 as i64).wrapping_sub(12_i64)) as u64);
            return Some(if ((l.v489 as i64) >= 12_i64) { 1665 } else { 1666 });
        }
        1665 => {
            l.v489 = (12_i64 as u64);
            return Some(1666);
        }
        1666 => {
            l.v491 = ((l.v490 as i64).wrapping_neg());
            l.v492 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v488.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v492 as i64) != 0_i64) { 1667 } else { 1668 });
        }
        1667 => {
            l.v491 = (l.v492 as i64);
            return Some(1668);
        }
        1668 => {
            l.v493 = (((if (l.v491 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v491 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v7 = (l.v7 as i64).wrapping_add(1_i64) as i64;
            l.v6 = (l.v6 as i64).wrapping_sub(24_i64);
            l.v488 = l.v11;
            return Some(if ((l.v493 as i64) == 1_i64) { 1661 } else { 1669 });
        }
        1669 => {
            return Some(if ((l.v493 as i64) == 0_i64) { 1670 } else { 1674 });
        }
        1670 => {
            l.v6 = l.v1201;
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v1201);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), ((l.v1270 as i64).wrapping_add(0_i64)));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v7);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            l.v7 = (l.v7 as i64).wrapping_mul(32_i64);
            l.v494 = ((l.v1201.wrapping_add(l.v7)) as i128);
            let _ = ((l.s2.wrapping_add(16_i64)), (l.v1201.wrapping_add((l.v7.wrapping_add(16_i64)))));
            let _ = (l.s2, (l.v494 as i64));
            let _ = qmemcpy(&[(l.v1201.wrapping_add(l.v7)), l.v1278, 32_i64]);
            return Some(if ((l.s2.wrapping_add(0_i64)) != 255_i64) { 1671 } else { 1672 });
        }
        1671 => {
            let _ = sub_cd6a26(&[0_i64]);
            return Some(1672);
        }
        1672 => {
            return Some(1683);
        }
        1673 => {
            return Some(1674);
        }
        1674 => {
            return Some(1675);
        }
        1675 => {
            return Some(if (((l.v1270 as i64).wrapping_add(0_i64)) != 0_i64) { 1676 } else { 1678 });
        }
        1676 => {
            let _ = ((((l.v1270 as i64).wrapping_add(0_i64)).wrapping_neg()).wrapping_neg());
            l.v487 = (l.v1201.wrapping_add(((8_i64.wrapping_mul(l.v7)).wrapping_add(632_i64))));
            return Some(1659);
        }
        1677 => {
            return Some(1678);
        }
        1678 => {
            return Some(1680);
        }
        1679 => {
            return Some(1659);
        }
        _ => None,
    }
}

// split-helper 43/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=1680..1720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part42(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaf5da = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1680 => {
            let _ = ((l.ptr.wrapping_add(2_i64)), l.v1201);
            let _ = (((l.ptr.wrapping_add(3_i64)).wrapping_add(0_i64)), l.v7);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 12_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v8);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 12_i64);
            l.v496 = 0_i64;
            l.v495 = 3_i64;
            return Some(1682);
        }
        1681 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 12_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v8);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 12_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), 0_i64);
            l.v495 = 4_i64;
            l.v496 = 0_i64;
            return Some(1682);
        }
        1682 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(l.v495)), l.v496);
            let _ = sub_eaf5da(&[0_i64, 0_i64, 0_i64]);
            return Some(1683);
        }
        1683 => {
            l.v497 = malloc(&[0_i64]);
            return Some(if (l.v497 == 0_i64) { 1684 } else { 1686 });
        }
        1684 => {
            return Some(3237);
        }
        1685 => {
            return Some(1686);
        }
        1686 => {
            l.v8 = l.v497;
            let _ = ((l.v497.wrapping_add(2_i64)), 29797_i64);
            let _ = (l.v497, 1819042167_i64);
            let _ = ((((l.v1278.wrapping_add(0_i64)) as u8) as i64), 2_i64);
            let _ = ((l.v1278.wrapping_add(1_i64)), 0_i64);
            l.v498 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 1687 } else { 1710 });
        }
        1687 => {
            l.v1202 = (0_i64.wrapping_add(1_i64));
            l.v9 = 0_i64;
            return Some(1688);
        }
        1688 => {
            return Some(if (2_i64 != 0_i64) { 1689 } else { 1709 });
        }
        1689 => {
            l.v499 = (l.v498.wrapping_add(360_i64));
            let _ = (((l.v1270 as i64).wrapping_add(0_i64)), l.v498);
            l.v1281 = (l.v498.wrapping_add(626_i64));
            l.v6 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v1281))));
            l.v7 = -1_i64;
            return Some(1690);
        }
        1690 => {
            return Some(if (l.v6 == 0_i64) { 1691 } else { 1693 });
        }
        1691 => {
            l.v7 = l.v1281;
            return Some(1704);
        }
        1692 => {
            return Some(1693);
        }
        1693 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v500 = (l.v499.wrapping_add(24_i64));
            l.v501 = ((l.v499.wrapping_add(16_i64)) as u64);
            l.v502 = (((l.v501 as i64).wrapping_sub(6_i64)) as u64);
            return Some(if ((l.v501 as i64) >= 6_i64) { 1694 } else { 1695 });
        }
        1694 => {
            l.v501 = (6_i64 as u64);
            return Some(1695);
        }
        1695 => {
            l.v503 = ((l.v502 as i64).wrapping_neg());
            l.v504 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v499.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v504 as i64) != 0_i64) { 1696 } else { 1697 });
        }
        1696 => {
            l.v503 = (l.v504 as i64);
            return Some(1697);
        }
        1697 => {
            l.v505 = (((if (l.v503 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v503 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v7 = (l.v7 as i64).wrapping_add(1_i64) as i64;
            l.v6 = (l.v6 as i64).wrapping_sub(24_i64);
            l.v499 = l.v500;
            return Some(if ((l.v505 as i64) == 1_i64) { 1690 } else { 1698 });
        }
        1698 => {
            return Some(if ((l.v505 as i64) == 0_i64) { 1699 } else { 1703 });
        }
        1699 => {
            l.v6 = ((l.v1270 as i64).wrapping_add(0_i64));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), ((l.v1270 as i64).wrapping_add(0_i64)));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v1202);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v7);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            l.v7 = (l.v7 as i64).wrapping_mul(32_i64);
            l.v506 = ((l.v6.wrapping_add(l.v7)) as i128);
            let _ = ((l.s2.wrapping_add(16_i64)), (l.v6.wrapping_add((l.v7.wrapping_add(16_i64)))));
            let _ = (l.s2, (l.v506 as i64));
            let _ = qmemcpy(&[(l.v6.wrapping_add(l.v7)), l.v1278, 32_i64]);
            return Some(if ((l.s2.wrapping_add(0_i64)) != 255_i64) { 1700 } else { 1701 });
        }
        1700 => {
            let _ = sub_cd6a26(&[0_i64]);
            return Some(1701);
        }
        1701 => {
            return Some(1712);
        }
        1702 => {
            return Some(1703);
        }
        1703 => {
            return Some(1704);
        }
        1704 => {
            return Some(if (l.v1202 != 0_i64) { 1705 } else { 1707 });
        }
        1705 => {
            l.v1202 = (l.v1202 as i64).wrapping_sub(1_i64) as i64;
            l.v498 = (((l.v1270 as i64).wrapping_add(0_i64)).wrapping_add(((8_i64.wrapping_mul(l.v7)).wrapping_add(632_i64))));
            return Some(1688);
        }
        1706 => {
            return Some(1707);
        }
        1707 => {
            return Some(1709);
        }
        1708 => {
            return Some(1688);
        }
        1709 => {
            let _ = ((l.ptr.wrapping_add(2_i64)), ((l.v1270 as i64).wrapping_add(0_i64)));
            let _ = (((l.ptr.wrapping_add(3_i64)).wrapping_add(0_i64)), l.v7);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v8);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 6_i64);
            l.v508 = 0_i64;
            l.v507 = 3_i64;
            return Some(1711);
        }
        1710 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v497);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), 0_i64);
            l.v507 = 4_i64;
            l.v508 = 0_i64;
            return Some(1711);
        }
        1711 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(l.v507)), l.v508);
            let _ = sub_eaf5da(&[0_i64, 0_i64, 0_i64]);
            return Some(1712);
        }
        1712 => {
            let _ = ((l.s2.wrapping_add(7_i64)), 0_i64);
            let _ = ((l.s2.wrapping_add(23_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 5_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), l.s2);
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            l.v11 = l.ptr;
            let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) });
            let _ = sub_cd6a26(&[0_i64]);
            return Some(1713);
        }
        1713 => {
            l.v509 = l.ptr;
            l.v510 = (-1_i64 as i8);
            return Some(if ((0_i64.wrapping_add(0_i64)) == 5_i64) { 1714 } else { 1765 });
        }
        1714 => {
            l.v511 = (0_i64.wrapping_add(1_i64));
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 1715 } else { 1764 });
        }
        1715 => {
            let _ = (((l.v1270 as i64).wrapping_add(0_i64)), (0_i64.wrapping_add(2_i64)));
            l.v7 = 0_i64;
            l.v9 = 0_i64;
            return Some(1716);
        }
        1716 => {
            return Some(if (2_i64 != 0_i64) { 1717 } else { 1762 });
        }
        1717 => {
            l.v512 = (l.v511.wrapping_add(360_i64));
            l.v1203 = l.v511;
            l.v1281 = (l.v511.wrapping_add(626_i64));
            l.v6 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v1281))));
            l.v11 = -1_i64;
            return Some(1718);
        }
        1718 => {
            return Some(if (l.v6 == 0_i64) { 1719 } else { 1721 });
        }
        1719 => {
            l.v11 = l.v1281;
            return Some(1757);
        }
        _ => None,
    }
}

// split-helper 44/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=1720..1760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part43(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edd251 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edd2e8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1720 => {
            return Some(1721);
        }
        1721 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v8 = (l.v512.wrapping_add(24_i64));
            l.v513 = ((l.v512.wrapping_add(16_i64)) as u64);
            l.v514 = (((l.v513 as i64).wrapping_sub(3_i64)) as u64);
            return Some(if ((l.v513 as i64) >= 3_i64) { 1722 } else { 1723 });
        }
        1722 => {
            l.v513 = (3_i64 as u64);
            return Some(1723);
        }
        1723 => {
            l.v515 = ((l.v514 as i64).wrapping_neg());
            l.v516 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v512.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v516 as i64) != 0_i64) { 1724 } else { 1725 });
        }
        1724 => {
            l.v515 = (l.v516 as i64);
            return Some(1725);
        }
        1725 => {
            l.v517 = (((if (l.v515 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v515 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v11 = (l.v11 as i64).wrapping_add(1_i64) as i64;
            l.v6 = (l.v6 as i64).wrapping_sub(24_i64);
            l.v512 = l.v8;
            return Some(if ((l.v517 as i64) == 1_i64) { 1718 } else { 1726 });
        }
        1726 => {
            return Some(if ((l.v517 as i64) == 0_i64) { 1727 } else { 1756 });
        }
        1727 => {
            l.v11 = (l.v11 as i64).wrapping_mul(32_i64);
            l.v518 = (l.v1203.wrapping_add(l.v11));
            return Some(match (l.v1203.wrapping_add(l.v11)) {
                0_i64 => 1729, /* unrecovered variant at 0x863ca0 */
                1_i64 => 1731, /* unrecovered variant at 0x863ca0 */
                2_i64 => 1735, /* unrecovered variant at 0x863ca0 */
                3_i64 => 1745, /* unrecovered variant at 0x863ca0 */
                _ => 1749, /* unrecovered default arm at 0x863ca0 */
            });
        }
        1728 => {
            return Some(1729);
        }
        1729 => {
            return Some(1763);
        }
        1730 => {
            return Some(1731);
        }
        1731 => {
            l.v509 = l.ptr;
            l.v510 = (-1_i64 as i8);
            return Some(if ((l.v518.wrapping_add(1_i64)) == 1_i64) { 1732 } else { 1733 });
        }
        1732 => {
            let _ = ((l.s2.wrapping_add(1_i64)), (l.v518.wrapping_add(1_i64)));
            l.v509 = l.s2;
            l.v510 = (1_i64 as i8);
            return Some(1733);
        }
        1733 => {
            return Some(1754);
        }
        1734 => {
            return Some(1735);
        }
        1735 => {
            l.v529 = (l.v518.wrapping_add(8_i64));
            l.v509 = l.ptr;
            l.v510 = (-1_i64 as i8);
            return Some(if (l.v529 != 0_i64) { 1736 } else { 1740 });
        }
        1736 => {
            return Some(if (l.v529 == 1_i64) { 1737 } else { 1738 });
        }
        1737 => {
            l.v530 = ((l.v518.wrapping_add(16_i64)) as f64);
            return Some(1739);
        }
        1738 => {
            l.v530 = ((l.v518.wrapping_add(16_i64)) as f64);
            return Some(1739);
        }
        1739 => {
            return Some(1741);
        }
        1740 => {
            l.v565 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v518.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v530 = (((_mm_unpackhi_pd(&[(l.v565 as i64), (l.v565 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v565 as i64).wrapping_add(0_i64)))) as f64);
            return Some(1741);
        }
        1741 => {
            return Some(if ((l.v530 as i64) != ((0.0_f64).to_bits() as i64)) { 1742 } else { 1743 });
        }
        1742 => {
            let _ = ((l.s2.wrapping_add(8_i64)), (l.v518.wrapping_add(8_i64)));
            l.v509 = l.s2;
            l.v510 = (2_i64 as i8);
            return Some(1743);
        }
        1743 => {
            return Some(1754);
        }
        1744 => {
            return Some(1745);
        }
        1745 => {
            l.v509 = l.ptr;
            l.v510 = (-1_i64 as i8);
            return Some(if ((l.v518.wrapping_add(24_i64)) != 0_i64) { 1746 } else { 1747 });
        }
        1746 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = sub_30da80(&[(0_i64.wrapping_add(8_i64)), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v518.wrapping_add(16_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v518.wrapping_add(24_i64))]); 0_i64 })]);
            l.v509 = l.s2;
            l.v510 = (3_i64 as i8);
            return Some(1747);
        }
        1747 => {
            return Some(1754);
        }
        1748 => {
            return Some(1749);
        }
        1749 => {
            l.v531 = (l.v518.wrapping_add(8_i64));
            return Some(if ((l.v1203.wrapping_add(l.v11)) == 4_i64) { 1750 } else { 1751 });
        }
        1750 => {
            let _ = sub_edd251(&[(0_i64.wrapping_add(8_i64)), 0_i64]);
            l.v509 = l.s2;
            l.v510 = (4_i64 as i8);
            return Some(1752);
        }
        1751 => {
            let _ = sub_edd2e8(&[(0_i64.wrapping_add(8_i64)), 0_i64]);
            l.v509 = l.s2;
            l.v510 = (5_i64 as i8);
            return Some(1752);
        }
        1752 => {
            return Some(1754);
        }
        1753 => {
            return Some(1754);
        }
        1754 => {
            return Some(1766);
        }
        1755 => {
            return Some(1756);
        }
        1756 => {
            return Some(1757);
        }
        1757 => {
            return Some(if (((l.v1270 as i64).wrapping_add(0_i64)) != 0_i64) { 1758 } else { 1760 });
        }
        1758 => {
            let _ = ((((l.v1270 as i64).wrapping_add(0_i64)).wrapping_neg()).wrapping_neg());
            l.v511 = (l.v1203.wrapping_add(((8_i64.wrapping_mul(l.v11)).wrapping_add(632_i64))));
            return Some(1716);
        }
        1759 => {
            return Some(1760);
        }
        _ => None,
    }
}

// split-helper 45/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=1760..1800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part44(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1760 => {
            return Some(1762);
        }
        1761 => {
            return Some(1716);
        }
        1762 => {
            return Some(1763);
        }
        1763 => {
            l.v509 = l.ptr;
            l.v510 = (-1_i64 as i8);
            return Some(1764);
        }
        1764 => {
            return Some(1765);
        }
        1765 => {
            return Some(1766);
        }
        1766 => {
            let _ = ((l.s2.wrapping_add(0_i64)), (l.v510 as i64));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 2_i64);
            let _ = ((l.ptr.wrapping_add(8_i64)), 0_i64);
            l.v566 = ((l.v509.wrapping_add(1_i64)) as i128);
            let _ = (0_i64, l.v509);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v566 as i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) != 5_i64) { 1767 } else { 1769 });
        }
        1767 => {
            return Some(1968);
        }
        1768 => {
            return Some(1769);
        }
        1769 => {
            l.v8 = (0_i64.wrapping_add(1_i64));
            return Some(if ((0_i64.wrapping_add(1_i64)) == 0_i64) { 1770 } else { 1772 });
        }
        1770 => {
            return Some(1968);
        }
        1771 => {
            return Some(1772);
        }
        1772 => {
            let _ = (((l.v1270 as i64).wrapping_add(0_i64)), (0_i64.wrapping_add(2_i64)));
            l.v7 = 0_i64;
            return Some(1773);
        }
        1773 => {
            l.v567 = (l.v8.wrapping_add(360_i64));
            l.v1205 = (l.v8.wrapping_add(626_i64));
            l.v11 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v1205))));
            l.v9 = -1_i64;
            return Some(1774);
        }
        1774 => {
            return Some(if (l.v11 == 0_i64) { 1775 } else { 1781 });
        }
        1775 => {
            l.v9 = l.v1205;
            return Some(1776);
        }
        1776 => {
            l.v574 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v574 as i64) != 0_i64) { 1777 } else { 1779 });
        }
        1777 => {
            return Some(1968);
        }
        1778 => {
            return Some(1779);
        }
        1779 => {
            l.v8 = (l.v8.wrapping_add(((8_i64.wrapping_mul(l.v9)).wrapping_add(632_i64))));
            return Some(1773);
        }
        1780 => {
            return Some(1781);
        }
        1781 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v6 = (l.v567.wrapping_add(24_i64));
            l.v568 = ((l.v567.wrapping_add(16_i64)) as u64);
            l.v569 = (((l.v568 as i64).wrapping_sub(3_i64)) as u64);
            return Some(if ((l.v568 as i64) >= 3_i64) { 1782 } else { 1783 });
        }
        1782 => {
            l.v568 = (3_i64 as u64);
            return Some(1783);
        }
        1783 => {
            l.v570 = ((l.v569 as i64).wrapping_neg());
            l.v571 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v567.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v571 as i64) != 0_i64) { 1784 } else { 1785 });
        }
        1784 => {
            l.v570 = (l.v571 as i64);
            return Some(1785);
        }
        1785 => {
            l.v573 = (((if (l.v570 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v570 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v9 = (l.v9 as i64).wrapping_add(1_i64) as i64;
            l.v11 = (l.v11 as i64).wrapping_sub(24_i64);
            l.v567 = l.v6;
            return Some(if ((l.v573 as i64) == 1_i64) { 1774 } else { 1786 });
        }
        1786 => {
            return Some(if ((l.v573 as i64) != 0_i64) { 1787 } else { 1789 });
        }
        1787 => {
            return Some(1776);
        }
        1788 => {
            return Some(1789);
        }
        1789 => {
            l.v9 = (l.v9 as i64).wrapping_mul(32_i64);
            l.v8 = (l.v8 as i64).wrapping_add(l.v9);
            l.i = (l.v8 as i32);
            return Some(1790);
        }
        1790 => {
            return Some(if ((l.i as i64) == 4_i64) { 1791 } else { 1796 });
        }
        1791 => {
            return Some(if ((l.v8.wrapping_add(24_i64)) != 1_i64) { 1793 } else { 1795 });
        }
        1792 => {
            l.i = (l.v8 as i32);
            return Some(1790);
        }
        1793 => {
            return Some(1968);
        }
        1794 => {
            return Some(1795);
        }
        1795 => {
            l.v8 = (l.v8.wrapping_add(16_i64));
            return Some(1790);
        }
        1796 => {
            return Some(match (l.i as i64) {
                0_i64 => 1798, /* unrecovered variant at 0x863ca0 */
                5_i64 => 1799, /* unrecovered variant at 0x863ca0 */
                1_i64 => 1801, /* unrecovered variant at 0x863ca0 */
                2_i64 => 1803, /* unrecovered variant at 0x863ca0 */
                3_i64 => 1811, /* unrecovered variant at 0x863ca0 */
                _ => 1833, /* unrecovered default arm at 0x863ca0 */
            });
        }
        1797 => {
            return Some(1798);
        }
        1798 => {
            return Some(1799);
        }
        1799 => {
            return Some(1968);
        }
        _ => None,
    }
}

// split-helper 46/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=1800..1840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part45(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaf5da = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1800 => {
            return Some(1801);
        }
        1801 => {
            l.v576 = ((l.v8.wrapping_add(1_i64)) as f64);
            return Some(1812);
        }
        1802 => {
            return Some(1803);
        }
        1803 => {
            l.v577 = (l.v8.wrapping_add(8_i64));
            return Some(if (l.v577 != 0_i64) { 1804 } else { 1808 });
        }
        1804 => {
            return Some(if (l.v577 == 1_i64) { 1805 } else { 1806 });
        }
        1805 => {
            l.v576 = ((l.v8.wrapping_add(16_i64)) as f64);
            return Some(1807);
        }
        1806 => {
            l.v576 = ((l.v8.wrapping_add(16_i64)) as f64);
            return Some(1807);
        }
        1807 => {
            return Some(1809);
        }
        1808 => {
            l.v578 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v8.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v576 = (((_mm_unpackhi_pd(&[(l.v578 as i64), (l.v578 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v578 as i64).wrapping_add(0_i64)))) as f64);
            return Some(1809);
        }
        1809 => {
            return Some(1812);
        }
        1810 => {
            return Some(1811);
        }
        1811 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v576 = (sub_a05bb0(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v8.wrapping_add(16_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v8.wrapping_add(24_i64))]); 0_i64 }), 0_i64]) as f64);
            return Some(1812);
        }
        1812 => {
            return Some(if ((l.v576 as i64) <= ((0.0_f64).to_bits() as i64)) { 1813 } else { 1815 });
        }
        1813 => {
            return Some(1968);
        }
        1814 => {
            return Some(1815);
        }
        1815 => {
            let _ = ((l.v1271.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v1271.wrapping_add(2_i64)), 0_i64);
            l.v579 = malloc(&[0_i64]);
            return Some(if (l.v579 == 0_i64) { 1816 } else { 1818 });
        }
        1816 => {
            return Some(2103);
        }
        1817 => {
            return Some(1818);
        }
        1818 => {
            l.v7 = l.v579;
            let _ = (l.v579, 1835365481_i64);
            l.v580 = malloc(&[0_i64]);
            return Some(if (l.v580 == 0_i64) { 1819 } else { 1821 });
        }
        1819 => {
            return Some(3029);
        }
        1820 => {
            return Some(1821);
        }
        1821 => {
            let _ = ((l.v580.wrapping_add(2_i64)), 112_i64);
            let _ = (l.v580, 28770_i64);
            let _ = ((((l.v1278.wrapping_add(0_i64)) as u8) as i64), 3_i64);
            let _ = ((l.v1278.wrapping_add(1_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = ((l.v1278.wrapping_add(2_i64)), l.v580);
            let _ = ((l.v1278.wrapping_add(3_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 4_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v7);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 4_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v1271);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = sub_eaf5da(&[0_i64, 0_i64, 0_i64]);
            l.v581 = malloc(&[0_i64]);
            return Some(if (l.v581 == 0_i64) { 1822 } else { 1824 });
        }
        1822 => {
            return Some(3261);
        }
        1823 => {
            return Some(1824);
        }
        1824 => {
            l.v8 = l.v581;
            let _ = (l.v581, 8104636957804424294_i64);
            let _ = ((l.v581.wrapping_add(8_i64)), 101_i64);
            l.v582 = malloc(&[0_i64]);
            return Some(if (l.v582 == 0_i64) { 1825 } else { 1827 });
        }
        1825 => {
            return Some(3237);
        }
        1826 => {
            return Some(1827);
        }
        1827 => {
            let _ = ((l.v582.wrapping_add(2_i64)), 25955_i64);
            let _ = (l.v582, 1920298867_i64);
            let _ = ((((l.v1278.wrapping_add(0_i64)) as u8) as i64), 3_i64);
            let _ = ((l.v1278.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v1278.wrapping_add(2_i64)), l.v582);
            let _ = ((l.v1278.wrapping_add(3_i64)), 0_i64);
            l.v583 = (l.v1271.wrapping_add(0_i64));
            return Some(if ((l.v1271.wrapping_add(0_i64)) == 0_i64) { 1828 } else { 1831 });
        }
        1828 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 9_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v8);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 9_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v1271);
            l.v591 = 4_i64;
            l.v592 = 0_i64;
            return Some(1829);
        }
        1829 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(l.v591)), l.v592);
            let _ = sub_eaf5da(&[0_i64, 0_i64, 0_i64]);
            return Some(1853);
        }
        1830 => {
            return Some(1831);
        }
        1831 => {
            let _ = (((l.v1270 as i64).wrapping_add(0_i64)), (l.v1271.wrapping_add(1_i64)));
            l.v6 = 9_i64;
            return Some(1833);
        }
        1832 => {
            return Some(1833);
        }
        1833 => {
            return Some(1834);
        }
        1834 => {
            l.v584 = (l.v583.wrapping_add(360_i64));
            l.v1206 = l.v583;
            l.v1281 = (l.v583.wrapping_add(626_i64));
            l.v9 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v1281))));
            l.v7 = -1_i64;
            return Some(1835);
        }
        1835 => {
            return Some(if (l.v9 == 0_i64) { 1836 } else { 1842 });
        }
        1836 => {
            l.v7 = l.v1281;
            return Some(1837);
        }
        1837 => {
            return Some(if (((l.v1270 as i64).wrapping_add(0_i64)) == 0_i64) { 1838 } else { 1840 });
        }
        1838 => {
            let _ = ((l.ptr.wrapping_add(2_i64)), l.v1206);
            let _ = (((l.ptr.wrapping_add(3_i64)).wrapping_add(0_i64)), l.v7);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 9_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v8);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 9_i64);
            l.v591 = 3_i64;
            l.v592 = l.v1271;
            return Some(1829);
        }
        1839 => {
            return Some(1840);
        }
        _ => None,
    }
}

// split-helper 47/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=1840..1880
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part46(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ed176d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1840 => {
            let _ = ((((l.v1270 as i64).wrapping_add(0_i64)).wrapping_neg()).wrapping_neg());
            l.v583 = (l.v1206.wrapping_add(((8_i64.wrapping_mul(l.v7)).wrapping_add(632_i64))));
            return Some(1834);
        }
        1841 => {
            return Some(1842);
        }
        1842 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v11 = (l.v584.wrapping_add(24_i64));
            l.v585 = ((l.v584.wrapping_add(16_i64)) as u64);
            l.v586 = (((l.v585 as i64).wrapping_sub(9_i64)) as u64);
            return Some(if ((l.v585 as i64) >= 9_i64) { 1843 } else { 1844 });
        }
        1843 => {
            l.v585 = (9_i64 as u64);
            return Some(1844);
        }
        1844 => {
            l.v587 = ((l.v586 as i64).wrapping_neg());
            l.v588 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v584.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v588 as i64) != 0_i64) { 1845 } else { 1846 });
        }
        1845 => {
            l.v587 = (l.v588 as i64);
            return Some(1846);
        }
        1846 => {
            l.v589 = (((if (l.v587 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v587 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v7 = (l.v7 as i64).wrapping_add(1_i64) as i64;
            l.v9 = (l.v9 as i64).wrapping_sub(24_i64);
            l.v584 = l.v11;
            return Some(if ((l.v589 as i64) == 1_i64) { 1835 } else { 1847 });
        }
        1847 => {
            return Some(if ((l.v589 as i64) != 0_i64) { 1848 } else { 1850 });
        }
        1848 => {
            return Some(1837);
        }
        1849 => {
            return Some(1850);
        }
        1850 => {
            l.v6 = l.v1206;
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v1206);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), ((l.v1270 as i64).wrapping_add(0_i64)));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v7);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), l.v1271);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            l.v7 = (l.v7 as i64).wrapping_mul(32_i64);
            l.v590 = ((l.v1206.wrapping_add(l.v7)) as i128);
            let _ = ((l.s2.wrapping_add(16_i64)), (l.v1206.wrapping_add((l.v7.wrapping_add(16_i64)))));
            let _ = (l.s2, (l.v590 as i64));
            let _ = qmemcpy(&[(l.v1206.wrapping_add(l.v7)), l.v1278, 32_i64]);
            return Some(if ((l.s2.wrapping_add(0_i64)) != 255_i64) { 1851 } else { 1852 });
        }
        1851 => {
            let _ = sub_cd6a26(&[0_i64]);
            return Some(1852);
        }
        1852 => {
            return Some(1853);
        }
        1853 => {
            l.v593 = malloc(&[0_i64]);
            return Some(if (l.v593 == 0_i64) { 1854 } else { 1856 });
        }
        1854 => {
            return Some(3237);
        }
        1855 => {
            return Some(1856);
        }
        1856 => {
            l.v8 = l.v593;
            let _ = ((l.v593.wrapping_add(2_i64)), 29806_i64);
            let _ = (l.v593, 1970236769_i64);
            return Some(if (((0_i64.wrapping_add(0_i64)) != 5_i64) || ({ let _ = ({ l.v594 = (0_i64.wrapping_add(1_i64)); (l.v594 as i64) }); ((0_i64.wrapping_add(1_i64)) == 0_i64) })) { 1857 } else { 1860 });
        }
        1857 => {
            return Some(1858);
        }
        1858 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            return Some(1879);
        }
        1859 => {
            return Some(1860);
        }
        1860 => {
            let _ = (((l.v1270 as i64).wrapping_add(0_i64)), (0_i64.wrapping_add(2_i64)));
            l.v7 = 0_i64;
            return Some(1861);
        }
        1861 => {
            l.v595 = (l.v594.wrapping_add(360_i64));
            l.v1207 = l.v594;
            l.v1281 = (l.v594.wrapping_add(626_i64));
            l.v11 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v1281))));
            l.v9 = -1_i64;
            return Some(1862);
        }
        1862 => {
            return Some(if (l.v11 == 0_i64) { 1863 } else { 1869 });
        }
        1863 => {
            l.v9 = l.v1281;
            return Some(1864);
        }
        1864 => {
            return Some(if (((l.v1270 as i64).wrapping_add(0_i64)) == 0_i64) { 1865 } else { 1867 });
        }
        1865 => {
            return Some(1858);
        }
        1866 => {
            return Some(1867);
        }
        1867 => {
            let _ = ((((l.v1270 as i64).wrapping_add(0_i64)).wrapping_neg()).wrapping_neg());
            l.v594 = (l.v1207.wrapping_add(((8_i64.wrapping_mul(l.v9)).wrapping_add(632_i64))));
            return Some(1861);
        }
        1868 => {
            return Some(1869);
        }
        1869 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v596 = (l.v595.wrapping_add(24_i64));
            l.v597 = ((l.v595.wrapping_add(16_i64)) as u64);
            l.v598 = (((l.v597 as i64).wrapping_sub(3_i64)) as u64);
            return Some(if ((l.v597 as i64) >= 3_i64) { 1870 } else { 1871 });
        }
        1870 => {
            l.v597 = (3_i64 as u64);
            return Some(1871);
        }
        1871 => {
            l.v6 = ((l.v598 as i64).wrapping_neg());
            l.v599 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v595.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v599 as i64) != 0_i64) { 1872 } else { 1873 });
        }
        1872 => {
            l.v6 = (l.v599 as i64);
            return Some(1873);
        }
        1873 => {
            l.v600 = (((if (l.v6 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v6 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v9 = (l.v9 as i64).wrapping_add(1_i64) as i64;
            l.v11 = (l.v11 as i64).wrapping_sub(24_i64);
            l.v595 = l.v596;
            return Some(if ((l.v600 as i64) == 1_i64) { 1862 } else { 1874 });
        }
        1874 => {
            return Some(if ((l.v600 as i64) != 0_i64) { 1875 } else { 1877 });
        }
        1875 => {
            return Some(1864);
        }
        1876 => {
            return Some(1877);
        }
        1877 => {
            l.v9 = (l.v9 as i64).wrapping_mul(32_i64);
            let _ = sub_ed176d(&[0_i64, (0_i64.wrapping_add(l.v1207))]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 1878 } else { 3576 });
        }
        1878 => {
            return Some(1879);
        }
        1879 => {
            let _ = qmemcpy(&[l.v1278, l.ptr, 32_i64]);
            l.v601 = (l.v1271.wrapping_add(0_i64));
            return Some(if ((l.v1271.wrapping_add(0_i64)) != 0_i64) { 1880 } else { 1903 });
        }
        _ => None,
    }
}

// split-helper 48/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=1880..1920
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part47(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaf5da = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1880 => {
            l.v1208 = (l.v1271.wrapping_add(1_i64));
            l.v6 = 6_i64;
            return Some(1881);
        }
        1881 => {
            return Some(if (2_i64 != 0_i64) { 1882 } else { 1902 });
        }
        1882 => {
            l.v602 = (l.v601.wrapping_add(360_i64));
            let _ = (((l.v1270 as i64).wrapping_add(0_i64)), l.v601);
            l.v1281 = (l.v601.wrapping_add(626_i64));
            l.v9 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v1281))));
            l.v603 = -1_i64;
            return Some(1883);
        }
        1883 => {
            return Some(if (l.v9 == 0_i64) { 1884 } else { 1886 });
        }
        1884 => {
            l.v603 = l.v1281;
            return Some(1897);
        }
        1885 => {
            return Some(1886);
        }
        1886 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v11 = (l.v602.wrapping_add(24_i64));
            l.v604 = ((l.v602.wrapping_add(16_i64)) as u64);
            l.v605 = (((l.v604 as i64).wrapping_sub(6_i64)) as u64);
            return Some(if ((l.v604 as i64) >= 6_i64) { 1887 } else { 1888 });
        }
        1887 => {
            l.v604 = (6_i64 as u64);
            return Some(1888);
        }
        1888 => {
            l.v7 = ((l.v605 as i64).wrapping_neg());
            l.v606 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v602.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v606 as i64) != 0_i64) { 1889 } else { 1890 });
        }
        1889 => {
            l.v7 = (l.v606 as i64);
            return Some(1890);
        }
        1890 => {
            l.v607 = (((if (l.v7 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v7 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v603 = (l.v603 as i64).wrapping_add(1_i64) as i64;
            l.v9 = (l.v9 as i64).wrapping_sub(24_i64);
            l.v602 = l.v11;
            return Some(if ((l.v607 as i64) == 1_i64) { 1883 } else { 1891 });
        }
        1891 => {
            return Some(if ((l.v607 as i64) == 0_i64) { 1892 } else { 1896 });
        }
        1892 => {
            l.v6 = ((l.v1270 as i64).wrapping_add(0_i64));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), ((l.v1270 as i64).wrapping_add(0_i64)));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v1208);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v603);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), l.v1271);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            l.v608 = (32_i64.wrapping_mul(l.v603));
            l.v609 = ((l.v6.wrapping_add(l.v608)) as i128);
            let _ = ((l.s2.wrapping_add(16_i64)), (l.v6.wrapping_add((l.v608.wrapping_add(16_i64)))));
            let _ = (l.s2, (l.v609 as i64));
            let _ = qmemcpy(&[(l.v6.wrapping_add(l.v608)), l.v1278, 32_i64]);
            return Some(if ((l.s2.wrapping_add(0_i64)) != 255_i64) { 1893 } else { 1894 });
        }
        1893 => {
            let _ = sub_cd6a26(&[0_i64]);
            return Some(1894);
        }
        1894 => {
            return Some(1905);
        }
        1895 => {
            return Some(1896);
        }
        1896 => {
            return Some(1897);
        }
        1897 => {
            return Some(if (l.v1208 != 0_i64) { 1898 } else { 1900 });
        }
        1898 => {
            l.v1208 = (l.v1208 as i64).wrapping_sub(1_i64) as i64;
            l.v601 = (((l.v1270 as i64).wrapping_add(0_i64)).wrapping_add(((8_i64.wrapping_mul(l.v603)).wrapping_add(632_i64))));
            return Some(1881);
        }
        1899 => {
            return Some(1900);
        }
        1900 => {
            return Some(1902);
        }
        1901 => {
            return Some(1881);
        }
        1902 => {
            let _ = ((l.ptr.wrapping_add(2_i64)), ((l.v1270 as i64).wrapping_add(0_i64)));
            let _ = (((l.ptr.wrapping_add(3_i64)).wrapping_add(0_i64)), l.v603);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v8);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 6_i64);
            l.v611 = l.v1271;
            l.v610 = 3_i64;
            return Some(1904);
        }
        1903 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v8);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v1271);
            l.v610 = 4_i64;
            l.v611 = 0_i64;
            return Some(1904);
        }
        1904 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(l.v610)), l.v611);
            let _ = sub_eaf5da(&[0_i64, 0_i64, 0_i64]);
            return Some(1905);
        }
        1905 => {
            l.v612 = malloc(&[0_i64]);
            return Some(if (l.v612 == 0_i64) { 1906 } else { 1908 });
        }
        1906 => {
            return Some(3263);
        }
        1907 => {
            return Some(1908);
        }
        1908 => {
            l.v8 = l.v612;
            let _ = qmemcpy(&[l.v612, ("item_context".as_ptr() as i64), 12_i64]);
            l.v613 = malloc(&[0_i64]);
            return Some(if (l.v613 == 0_i64) { 1909 } else { 1911 });
        }
        1909 => {
            return Some(3030);
        }
        1910 => {
            return Some(1911);
        }
        1911 => {
            let _ = ((l.v613.wrapping_add(3_i64)), 1852795251_i64);
            let _ = (l.v613, 1936943469_i64);
            let _ = ((((l.v1278.wrapping_add(0_i64)) as u8) as i64), 3_i64);
            let _ = ((l.v1278.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v1278.wrapping_add(2_i64)), l.v613);
            let _ = ((l.v1278.wrapping_add(3_i64)), 0_i64);
            l.v614 = (l.v1271.wrapping_add(0_i64));
            return Some(if ((l.v1271.wrapping_add(0_i64)) != 0_i64) { 1912 } else { 1935 });
        }
        1912 => {
            l.v1209 = (l.v1271.wrapping_add(1_i64));
            l.v6 = 12_i64;
            return Some(1913);
        }
        1913 => {
            return Some(if (2_i64 != 0_i64) { 1914 } else { 1934 });
        }
        1914 => {
            l.v615 = (l.v614.wrapping_add(360_i64));
            let _ = (((l.v1270 as i64).wrapping_add(0_i64)), l.v614);
            l.v1281 = (l.v614.wrapping_add(626_i64));
            l.v9 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v1281))));
            l.v616 = -1_i64;
            return Some(1915);
        }
        1915 => {
            return Some(if (l.v9 == 0_i64) { 1916 } else { 1918 });
        }
        1916 => {
            l.v616 = l.v1281;
            return Some(1929);
        }
        1917 => {
            return Some(1918);
        }
        1918 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v11 = (l.v615.wrapping_add(24_i64));
            l.v617 = ((l.v615.wrapping_add(16_i64)) as u64);
            l.v618 = (((l.v617 as i64).wrapping_sub(12_i64)) as u64);
            return Some(if ((l.v617 as i64) >= 12_i64) { 1919 } else { 1920 });
        }
        1919 => {
            l.v617 = (12_i64 as u64);
            return Some(1920);
        }
        _ => None,
    }
}

// split-helper 49/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=1920..1960
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part48(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaf5da = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ed176d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1920 => {
            l.v7 = ((l.v618 as i64).wrapping_neg());
            l.v619 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v615.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v619 as i64) != 0_i64) { 1921 } else { 1922 });
        }
        1921 => {
            l.v7 = (l.v619 as i64);
            return Some(1922);
        }
        1922 => {
            l.v620 = (((if (l.v7 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v7 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v616 = (l.v616 as i64).wrapping_add(1_i64) as i64;
            l.v9 = (l.v9 as i64).wrapping_sub(24_i64);
            l.v615 = l.v11;
            return Some(if ((l.v620 as i64) == 1_i64) { 1915 } else { 1923 });
        }
        1923 => {
            return Some(if ((l.v620 as i64) == 0_i64) { 1924 } else { 1928 });
        }
        1924 => {
            l.v6 = ((l.v1270 as i64).wrapping_add(0_i64));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), ((l.v1270 as i64).wrapping_add(0_i64)));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v1209);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v616);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), l.v1271);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            l.v621 = (32_i64.wrapping_mul(l.v616));
            l.v622 = ((l.v6.wrapping_add(l.v621)) as i128);
            let _ = ((l.s2.wrapping_add(16_i64)), (l.v6.wrapping_add((l.v621.wrapping_add(16_i64)))));
            let _ = (l.s2, (l.v622 as i64));
            let _ = qmemcpy(&[(l.v6.wrapping_add(l.v621)), l.v1278, 32_i64]);
            return Some(if ((l.s2.wrapping_add(0_i64)) != 255_i64) { 1925 } else { 1926 });
        }
        1925 => {
            let _ = sub_cd6a26(&[0_i64]);
            return Some(1926);
        }
        1926 => {
            return Some(1937);
        }
        1927 => {
            return Some(1928);
        }
        1928 => {
            return Some(1929);
        }
        1929 => {
            return Some(if (l.v1209 != 0_i64) { 1930 } else { 1932 });
        }
        1930 => {
            l.v1209 = (l.v1209 as i64).wrapping_sub(1_i64) as i64;
            l.v614 = (((l.v1270 as i64).wrapping_add(0_i64)).wrapping_add(((8_i64.wrapping_mul(l.v616)).wrapping_add(632_i64))));
            return Some(1913);
        }
        1931 => {
            return Some(1932);
        }
        1932 => {
            return Some(1934);
        }
        1933 => {
            return Some(1913);
        }
        1934 => {
            let _ = ((l.ptr.wrapping_add(2_i64)), ((l.v1270 as i64).wrapping_add(0_i64)));
            let _ = (((l.ptr.wrapping_add(3_i64)).wrapping_add(0_i64)), l.v616);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 12_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v8);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 12_i64);
            l.v624 = l.v1271;
            l.v623 = 3_i64;
            return Some(1936);
        }
        1935 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 12_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v8);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 12_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v1271);
            l.v623 = 4_i64;
            l.v624 = 0_i64;
            return Some(1936);
        }
        1936 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(l.v623)), l.v624);
            let _ = sub_eaf5da(&[0_i64, 0_i64, 0_i64]);
            return Some(1937);
        }
        1937 => {
            l.v625 = malloc(&[0_i64]);
            return Some(if (l.v625 == 0_i64) { 1938 } else { 1940 });
        }
        1938 => {
            return Some(3237);
        }
        1939 => {
            return Some(1940);
        }
        1940 => {
            l.v8 = l.v625;
            let _ = ((l.v625.wrapping_add(2_i64)), 29797_i64);
            let _ = (l.v625, 1819042167_i64);
            let _ = sub_ed176d(&[0_i64, 0_i64]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 1941 } else { 3575 });
        }
        1941 => {
            let _ = qmemcpy(&[l.v1278, l.ptr, 32_i64]);
            l.v626 = (l.v1271.wrapping_add(0_i64));
            return Some(if ((l.v1271.wrapping_add(0_i64)) != 0_i64) { 1942 } else { 1965 });
        }
        1942 => {
            l.v1210 = (l.v1271.wrapping_add(1_i64));
            l.v6 = 6_i64;
            return Some(1943);
        }
        1943 => {
            return Some(if (2_i64 != 0_i64) { 1944 } else { 1964 });
        }
        1944 => {
            l.v627 = (l.v626.wrapping_add(360_i64));
            let _ = (((l.v1270 as i64).wrapping_add(0_i64)), l.v626);
            l.v1281 = (l.v626.wrapping_add(626_i64));
            l.v9 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v1281))));
            l.v628 = -1_i64;
            return Some(1945);
        }
        1945 => {
            return Some(if (l.v9 == 0_i64) { 1946 } else { 1948 });
        }
        1946 => {
            l.v628 = l.v1281;
            return Some(1959);
        }
        1947 => {
            return Some(1948);
        }
        1948 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v629 = (l.v627.wrapping_add(24_i64));
            l.v630 = ((l.v627.wrapping_add(16_i64)) as u64);
            l.v631 = (((l.v630 as i64).wrapping_sub(6_i64)) as u64);
            return Some(if ((l.v630 as i64) >= 6_i64) { 1949 } else { 1950 });
        }
        1949 => {
            l.v630 = (6_i64 as u64);
            return Some(1950);
        }
        1950 => {
            l.v7 = ((l.v631 as i64).wrapping_neg());
            l.v632 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v627.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v632 as i64) != 0_i64) { 1951 } else { 1952 });
        }
        1951 => {
            l.v7 = (l.v632 as i64);
            return Some(1952);
        }
        1952 => {
            l.v633 = (((if (l.v7 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v7 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v628 = (l.v628 as i64).wrapping_add(1_i64) as i64;
            l.v9 = (l.v9 as i64).wrapping_sub(24_i64);
            l.v627 = l.v629;
            return Some(if ((l.v633 as i64) == 1_i64) { 1945 } else { 1953 });
        }
        1953 => {
            return Some(if ((l.v633 as i64) == 0_i64) { 1954 } else { 1958 });
        }
        1954 => {
            l.v6 = ((l.v1270 as i64).wrapping_add(0_i64));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), ((l.v1270 as i64).wrapping_add(0_i64)));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v1210);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v628);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), l.v1271);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            l.v634 = (32_i64.wrapping_mul(l.v628));
            l.v635 = ((l.v6.wrapping_add(l.v634)) as i128);
            let _ = ((l.s2.wrapping_add(16_i64)), (l.v6.wrapping_add((l.v634.wrapping_add(16_i64)))));
            let _ = (l.s2, (l.v635 as i64));
            let _ = qmemcpy(&[(l.v6.wrapping_add(l.v634)), l.v1278, 32_i64]);
            return Some(if ((l.s2.wrapping_add(0_i64)) != 255_i64) { 1955 } else { 1956 });
        }
        1955 => {
            let _ = sub_cd6a26(&[0_i64]);
            return Some(1956);
        }
        1956 => {
            return Some(1967);
        }
        1957 => {
            return Some(1958);
        }
        1958 => {
            return Some(1959);
        }
        1959 => {
            return Some(if (l.v1210 != 0_i64) { 1960 } else { 1962 });
        }
        _ => None,
    }
}

// split-helper 50/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=1960..2000
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part49(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaf5da = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1960 => {
            l.v1210 = (l.v1210 as i64).wrapping_sub(1_i64) as i64;
            l.v626 = (((l.v1270 as i64).wrapping_add(0_i64)).wrapping_add(((8_i64.wrapping_mul(l.v628)).wrapping_add(632_i64))));
            return Some(1943);
        }
        1961 => {
            return Some(1962);
        }
        1962 => {
            return Some(1964);
        }
        1963 => {
            return Some(1943);
        }
        1964 => {
            let _ = ((l.ptr.wrapping_add(2_i64)), ((l.v1270 as i64).wrapping_add(0_i64)));
            let _ = (((l.ptr.wrapping_add(3_i64)).wrapping_add(0_i64)), l.v628);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v8);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 6_i64);
            l.v637 = l.v1271;
            l.v636 = 3_i64;
            return Some(1966);
        }
        1965 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v8);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v1271);
            l.v636 = 4_i64;
            l.v637 = 0_i64;
            return Some(1966);
        }
        1966 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(l.v636)), l.v637);
            let _ = sub_eaf5da(&[0_i64, 0_i64, 0_i64]);
            return Some(1967);
        }
        1967 => {
            let _ = qmemcpy(&[(l.s2.wrapping_add(7_i64)), l.v1271, 24_i64]);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 5_i64);
            let _ = qmemcpy(&[((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.s2, 31_i64]);
            l.v11 = l.ptr;
            let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) });
            let _ = sub_cd6a26(&[0_i64]);
            return Some(1968);
        }
        1968 => {
            return Some(if ((l.v1284.wrapping_sub((l.v1237 as i64))) > ((0.0_f64).to_bits() as i64)) { 1969 } else { 2105 });
        }
        1969 => {
            let _ = ((l.v1270 as i64), (l.v1284.wrapping_sub((l.v1237 as i64))));
            let _ = ((l.v1271.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v1271.wrapping_add(2_i64)), 0_i64);
            l.v638 = malloc(&[0_i64]);
            return Some(if (l.v638 != 0_i64) { 1970 } else { 2102 });
        }
        1970 => {
            l.v7 = l.v638;
            let _ = (l.v638, 1835365481_i64);
            l.v639 = malloc(&[0_i64]);
            return Some(if (l.v639 == 0_i64) { 1971 } else { 1973 });
        }
        1971 => {
            return Some(3029);
        }
        1972 => {
            return Some(1973);
        }
        1973 => {
            let _ = ((l.v639.wrapping_add(2_i64)), 112_i64);
            let _ = (l.v639, 28770_i64);
            let _ = ((((l.v1278.wrapping_add(0_i64)) as u8) as i64), 3_i64);
            let _ = ((l.v1278.wrapping_add(1_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = ((l.v1278.wrapping_add(2_i64)), l.v639);
            let _ = ((l.v1278.wrapping_add(3_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 4_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v7);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 4_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v1271);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = sub_eaf5da(&[0_i64, 0_i64, 0_i64]);
            l.v640 = malloc(&[0_i64]);
            return Some(if (l.v640 == 0_i64) { 1974 } else { 1976 });
        }
        1974 => {
            return Some(3261);
        }
        1975 => {
            return Some(1976);
        }
        1976 => {
            l.v8 = l.v640;
            let _ = (l.v640, 8104636957804424294_i64);
            let _ = ((l.v640.wrapping_add(8_i64)), 101_i64);
            l.v641 = malloc(&[0_i64]);
            return Some(if (l.v641 == 0_i64) { 1977 } else { 1979 });
        }
        1977 => {
            return Some(3237);
        }
        1978 => {
            return Some(1979);
        }
        1979 => {
            let _ = ((l.v641.wrapping_add(2_i64)), 25955_i64);
            let _ = (l.v641, 1920298867_i64);
            let _ = ((((l.v1278.wrapping_add(0_i64)) as u8) as i64), 3_i64);
            let _ = ((l.v1278.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v1278.wrapping_add(2_i64)), l.v641);
            let _ = ((l.v1278.wrapping_add(3_i64)), 0_i64);
            l.v642 = (l.v1271.wrapping_add(0_i64));
            return Some(if ((l.v1271.wrapping_add(0_i64)) != 0_i64) { 1980 } else { 2003 });
        }
        1980 => {
            l.v1211 = (l.v1271.wrapping_add(1_i64));
            l.v9 = 0_i64;
            return Some(1981);
        }
        1981 => {
            return Some(if (2_i64 != 0_i64) { 1982 } else { 2002 });
        }
        1982 => {
            l.v643 = (l.v642.wrapping_add(360_i64));
            l.v1239 = l.v642;
            l.v1281 = (l.v642.wrapping_add(626_i64));
            l.v6 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v1281))));
            l.v644 = -1_i64;
            return Some(1983);
        }
        1983 => {
            return Some(if (l.v6 == 0_i64) { 1984 } else { 1986 });
        }
        1984 => {
            l.v644 = l.v1281;
            return Some(1997);
        }
        1985 => {
            return Some(1986);
        }
        1986 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v7 = (l.v643.wrapping_add(24_i64));
            l.v645 = ((l.v643.wrapping_add(16_i64)) as u64);
            l.v646 = (((l.v645 as i64).wrapping_sub(9_i64)) as u64);
            return Some(if ((l.v645 as i64) >= 9_i64) { 1987 } else { 1988 });
        }
        1987 => {
            l.v645 = (9_i64 as u64);
            return Some(1988);
        }
        1988 => {
            l.v11 = ((l.v646 as i64).wrapping_neg());
            l.v647 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v643.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v647 as i64) != 0_i64) { 1989 } else { 1990 });
        }
        1989 => {
            l.v11 = (l.v647 as i64);
            return Some(1990);
        }
        1990 => {
            l.v648 = (((if (l.v11 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v11 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v644 = (l.v644 as i64).wrapping_add(1_i64) as i64;
            l.v6 = (l.v6 as i64).wrapping_sub(24_i64);
            l.v643 = l.v7;
            return Some(if ((l.v648 as i64) == 1_i64) { 1983 } else { 1991 });
        }
        1991 => {
            return Some(if ((l.v648 as i64) == 0_i64) { 1992 } else { 1996 });
        }
        1992 => {
            l.v6 = l.v1239;
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v1239);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v1211);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v644);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), l.v1271);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            l.v649 = (32_i64.wrapping_mul(l.v644));
            l.v650 = ((l.v1239.wrapping_add(l.v649)) as i128);
            let _ = ((l.s2.wrapping_add(16_i64)), (l.v1239.wrapping_add((l.v649.wrapping_add(16_i64)))));
            let _ = (l.s2, (l.v650 as i64));
            let _ = qmemcpy(&[(l.v1239.wrapping_add(l.v649)), l.v1278, 32_i64]);
            return Some(if ((l.s2.wrapping_add(0_i64)) != 255_i64) { 1993 } else { 1994 });
        }
        1993 => {
            let _ = sub_cd6a26(&[0_i64]);
            return Some(1994);
        }
        1994 => {
            return Some(2005);
        }
        1995 => {
            return Some(1996);
        }
        1996 => {
            return Some(1997);
        }
        1997 => {
            return Some(if (l.v1211 != 0_i64) { 1998 } else { 2000 });
        }
        1998 => {
            l.v1211 = (l.v1211 as i64).wrapping_sub(1_i64) as i64;
            l.v642 = (l.v1239.wrapping_add(((8_i64.wrapping_mul(l.v644)).wrapping_add(632_i64))));
            return Some(1981);
        }
        1999 => {
            return Some(2000);
        }
        _ => None,
    }
}

// split-helper 51/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=2000..2040
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part50(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1776f90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaf5da = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2000 => {
            return Some(2002);
        }
        2001 => {
            return Some(1981);
        }
        2002 => {
            let _ = ((l.ptr.wrapping_add(2_i64)), l.v1239);
            let _ = (((l.ptr.wrapping_add(3_i64)).wrapping_add(0_i64)), l.v644);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 9_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v8);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 9_i64);
            l.v651 = 3_i64;
            l.v652 = l.v1271;
            return Some(2004);
        }
        2003 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 9_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v8);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 9_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v1271);
            l.v651 = 4_i64;
            l.v652 = 0_i64;
            return Some(2004);
        }
        2004 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(l.v651)), l.v652);
            let _ = sub_eaf5da(&[0_i64, 0_i64, 0_i64]);
            return Some(2005);
        }
        2005 => {
            l.v653 = malloc(&[0_i64]);
            return Some(if (l.v653 == 0_i64) { 2006 } else { 2008 });
        }
        2006 => {
            return Some(3237);
        }
        2007 => {
            return Some(2008);
        }
        2008 => {
            l.v8 = l.v653;
            let _ = ((l.v653.wrapping_add(2_i64)), 29806_i64);
            let _ = (l.v653, 1970236769_i64);
            l.v659 = ((l.v1270 as i64).wrapping_add(0_i64));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            return Some(if ((l.v1270 as i64) == 0_i64) { 2009 } else { 2010 });
        }
        2009 => {
            l.v660 = (0_i64 as i8);
            return Some(2011);
        }
        2010 => {
            let _ = sub_1776f90(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v659 = ((l.v1270 as i64).wrapping_add(0_i64));
            l.v660 = (2_i64 as i8);
            return Some(2011);
        }
        2011 => {
            let _ = ((((l.v1278.wrapping_add(0_i64)) as u8) as i64), (l.v660 as i64));
            let _ = ((l.v1278.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v1278.wrapping_add(2_i64)), l.v659);
            l.v661 = (l.v1271.wrapping_add(0_i64));
            return Some(if ((l.v1271.wrapping_add(0_i64)) != 0_i64) { 2012 } else { 2035 });
        }
        2012 => {
            l.v1212 = (l.v1271.wrapping_add(1_i64));
            l.v9 = 0_i64;
            return Some(2013);
        }
        2013 => {
            return Some(if (2_i64 != 0_i64) { 2014 } else { 2034 });
        }
        2014 => {
            l.v662 = (l.v661.wrapping_add(360_i64));
            l.v1240 = l.v661;
            let _ = (((l.v1270 as i64).wrapping_add(0_i64)), (l.v661.wrapping_add(626_i64)));
            l.v6 = (3_i64.wrapping_mul((8_i64.wrapping_mul(((l.v1270 as i64).wrapping_add(0_i64))))));
            l.v7 = -1_i64;
            return Some(2015);
        }
        2015 => {
            return Some(if (l.v6 == 0_i64) { 2016 } else { 2018 });
        }
        2016 => {
            l.v7 = ((l.v1270 as i64).wrapping_add(0_i64));
            return Some(2029);
        }
        2017 => {
            return Some(2018);
        }
        2018 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v11 = (l.v662.wrapping_add(24_i64));
            l.v663 = ((l.v662.wrapping_add(16_i64)) as u64);
            l.v664 = (((l.v663 as i64).wrapping_sub(6_i64)) as u64);
            return Some(if ((l.v663 as i64) >= 6_i64) { 2019 } else { 2020 });
        }
        2019 => {
            l.v663 = (6_i64 as u64);
            return Some(2020);
        }
        2020 => {
            l.v665 = ((l.v664 as i64).wrapping_neg());
            l.v666 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v662.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v666 as i64) != 0_i64) { 2021 } else { 2022 });
        }
        2021 => {
            l.v665 = (l.v666 as i64);
            return Some(2022);
        }
        2022 => {
            l.v667 = (((if (l.v665 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v665 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v7 = (l.v7 as i64).wrapping_add(1_i64) as i64;
            l.v6 = (l.v6 as i64).wrapping_sub(24_i64);
            l.v662 = l.v11;
            return Some(if ((l.v667 as i64) == 1_i64) { 2015 } else { 2023 });
        }
        2023 => {
            return Some(if ((l.v667 as i64) == 0_i64) { 2024 } else { 2028 });
        }
        2024 => {
            l.v6 = l.v1240;
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v1240);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v1212);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v7);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), l.v1271);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            l.v7 = (l.v7 as i64).wrapping_mul(32_i64);
            l.v668 = ((l.v1240.wrapping_add(l.v7)) as i128);
            let _ = ((l.s2.wrapping_add(16_i64)), (l.v1240.wrapping_add((l.v7.wrapping_add(16_i64)))));
            let _ = (l.s2, (l.v668 as i64));
            let _ = qmemcpy(&[(l.v1240.wrapping_add(l.v7)), l.v1278, 32_i64]);
            return Some(if ((l.s2.wrapping_add(0_i64)) != 255_i64) { 2025 } else { 2026 });
        }
        2025 => {
            let _ = sub_cd6a26(&[0_i64]);
            return Some(2026);
        }
        2026 => {
            return Some(2037);
        }
        2027 => {
            return Some(2028);
        }
        2028 => {
            return Some(2029);
        }
        2029 => {
            return Some(if (l.v1212 != 0_i64) { 2030 } else { 2032 });
        }
        2030 => {
            l.v1212 = (l.v1212 as i64).wrapping_sub(1_i64) as i64;
            l.v661 = (l.v1240.wrapping_add(((8_i64.wrapping_mul(l.v7)).wrapping_add(632_i64))));
            return Some(2013);
        }
        2031 => {
            return Some(2032);
        }
        2032 => {
            return Some(2034);
        }
        2033 => {
            return Some(2013);
        }
        2034 => {
            let _ = ((l.ptr.wrapping_add(2_i64)), l.v1240);
            let _ = (((l.ptr.wrapping_add(3_i64)).wrapping_add(0_i64)), l.v7);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v8);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 6_i64);
            l.v670 = l.v1271;
            l.v669 = 3_i64;
            return Some(2036);
        }
        2035 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v8);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v1271);
            l.v669 = 4_i64;
            l.v670 = 0_i64;
            return Some(2036);
        }
        2036 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(l.v669)), l.v670);
            let _ = sub_eaf5da(&[0_i64, 0_i64, 0_i64]);
            return Some(2037);
        }
        2037 => {
            l.v671 = malloc(&[0_i64]);
            return Some(if (l.v671 == 0_i64) { 2038 } else { 2040 });
        }
        2038 => {
            return Some(3263);
        }
        2039 => {
            return Some(2040);
        }
        _ => None,
    }
}

// split-helper 52/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=2040..2080
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part51(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaf5da = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ed176d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2040 => {
            l.v8 = l.v671;
            let _ = qmemcpy(&[l.v671, ("item_context".as_ptr() as i64), 12_i64]);
            l.v672 = malloc(&[0_i64]);
            return Some(if (l.v672 == 0_i64) { 2041 } else { 2043 });
        }
        2041 => {
            return Some(3260);
        }
        2042 => {
            return Some(2043);
        }
        2043 => {
            let _ = (l.v672, 8746391181324018023_i64);
            let _ = ((((l.v1278.wrapping_add(0_i64)) as u8) as i64), 3_i64);
            let _ = ((l.v1278.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v1278.wrapping_add(2_i64)), l.v672);
            let _ = ((l.v1278.wrapping_add(3_i64)), 0_i64);
            l.v673 = (l.v1271.wrapping_add(0_i64));
            return Some(if ((l.v1271.wrapping_add(0_i64)) != 0_i64) { 2044 } else { 2067 });
        }
        2044 => {
            l.v1213 = (l.v1271.wrapping_add(1_i64));
            l.v9 = 0_i64;
            return Some(2045);
        }
        2045 => {
            return Some(if (2_i64 != 0_i64) { 2046 } else { 2066 });
        }
        2046 => {
            l.v674 = (l.v673.wrapping_add(360_i64));
            l.v1241 = l.v673;
            let _ = (((l.v1270 as i64).wrapping_add(0_i64)), (l.v673.wrapping_add(626_i64)));
            l.v6 = (3_i64.wrapping_mul((8_i64.wrapping_mul(((l.v1270 as i64).wrapping_add(0_i64))))));
            l.v7 = -1_i64;
            return Some(2047);
        }
        2047 => {
            return Some(if (l.v6 == 0_i64) { 2048 } else { 2050 });
        }
        2048 => {
            l.v7 = ((l.v1270 as i64).wrapping_add(0_i64));
            return Some(2061);
        }
        2049 => {
            return Some(2050);
        }
        2050 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v11 = (l.v674.wrapping_add(24_i64));
            l.v675 = ((l.v674.wrapping_add(16_i64)) as u64);
            l.v676 = (((l.v675 as i64).wrapping_sub(12_i64)) as u64);
            return Some(if ((l.v675 as i64) >= 12_i64) { 2051 } else { 2052 });
        }
        2051 => {
            l.v675 = (12_i64 as u64);
            return Some(2052);
        }
        2052 => {
            l.v677 = ((l.v676 as i64).wrapping_neg());
            l.v678 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v674.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v678 as i64) != 0_i64) { 2053 } else { 2054 });
        }
        2053 => {
            l.v677 = (l.v678 as i64);
            return Some(2054);
        }
        2054 => {
            l.v679 = (((if (l.v677 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v677 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v7 = (l.v7 as i64).wrapping_add(1_i64) as i64;
            l.v6 = (l.v6 as i64).wrapping_sub(24_i64);
            l.v674 = l.v11;
            return Some(if ((l.v679 as i64) == 1_i64) { 2047 } else { 2055 });
        }
        2055 => {
            return Some(if ((l.v679 as i64) == 0_i64) { 2056 } else { 2060 });
        }
        2056 => {
            l.v6 = l.v1241;
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v1241);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v1213);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v7);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), l.v1271);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            l.v7 = (l.v7 as i64).wrapping_mul(32_i64);
            l.v680 = ((l.v1241.wrapping_add(l.v7)) as i128);
            let _ = ((l.s2.wrapping_add(16_i64)), (l.v1241.wrapping_add((l.v7.wrapping_add(16_i64)))));
            let _ = (l.s2, (l.v680 as i64));
            let _ = qmemcpy(&[(l.v1241.wrapping_add(l.v7)), l.v1278, 32_i64]);
            return Some(if ((l.s2.wrapping_add(0_i64)) != 255_i64) { 2057 } else { 2058 });
        }
        2057 => {
            let _ = sub_cd6a26(&[0_i64]);
            return Some(2058);
        }
        2058 => {
            return Some(2069);
        }
        2059 => {
            return Some(2060);
        }
        2060 => {
            return Some(2061);
        }
        2061 => {
            return Some(if (l.v1213 != 0_i64) { 2062 } else { 2064 });
        }
        2062 => {
            l.v1213 = (l.v1213 as i64).wrapping_sub(1_i64) as i64;
            l.v673 = (l.v1241.wrapping_add(((8_i64.wrapping_mul(l.v7)).wrapping_add(632_i64))));
            return Some(2045);
        }
        2063 => {
            return Some(2064);
        }
        2064 => {
            return Some(2066);
        }
        2065 => {
            return Some(2045);
        }
        2066 => {
            let _ = ((l.ptr.wrapping_add(2_i64)), l.v1241);
            let _ = (((l.ptr.wrapping_add(3_i64)).wrapping_add(0_i64)), l.v7);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 12_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v8);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 12_i64);
            l.v682 = l.v1271;
            l.v681 = 3_i64;
            return Some(2068);
        }
        2067 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 12_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v8);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 12_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v1271);
            l.v681 = 4_i64;
            l.v682 = 0_i64;
            return Some(2068);
        }
        2068 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(l.v681)), l.v682);
            let _ = sub_eaf5da(&[0_i64, 0_i64, 0_i64]);
            return Some(2069);
        }
        2069 => {
            l.v683 = malloc(&[0_i64]);
            return Some(if (l.v683 == 0_i64) { 2070 } else { 2072 });
        }
        2070 => {
            return Some(3237);
        }
        2071 => {
            return Some(2072);
        }
        2072 => {
            l.v8 = l.v683;
            let _ = ((l.v683.wrapping_add(2_i64)), 29797_i64);
            let _ = (l.v683, 1819042167_i64);
            let _ = sub_ed176d(&[0_i64, 0_i64]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 2073 } else { 2074 });
        }
        2073 => {
            let _ = (l.s2, ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(2074);
        }
        2074 => {
            let _ = qmemcpy(&[l.v1278, l.ptr, 32_i64]);
            l.v684 = (l.v1271.wrapping_add(0_i64));
            return Some(if ((l.v1271.wrapping_add(0_i64)) != 0_i64) { 2075 } else { 2098 });
        }
        2075 => {
            l.v1214 = (l.v1271.wrapping_add(1_i64));
            l.v9 = 0_i64;
            return Some(2076);
        }
        2076 => {
            return Some(if (2_i64 != 0_i64) { 2077 } else { 2097 });
        }
        2077 => {
            l.v685 = (l.v684.wrapping_add(360_i64));
            l.v1242 = l.v684;
            let _ = (((l.v1270 as i64).wrapping_add(0_i64)), (l.v684.wrapping_add(626_i64)));
            l.v6 = (3_i64.wrapping_mul((8_i64.wrapping_mul(((l.v1270 as i64).wrapping_add(0_i64))))));
            l.v7 = -1_i64;
            return Some(2078);
        }
        2078 => {
            return Some(if (l.v6 == 0_i64) { 2079 } else { 2081 });
        }
        2079 => {
            l.v7 = ((l.v1270 as i64).wrapping_add(0_i64));
            return Some(2092);
        }
        _ => None,
    }
}

// split-helper 53/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=2080..2120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part52(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaf5da = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2080 => {
            return Some(2081);
        }
        2081 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v686 = (l.v685.wrapping_add(24_i64));
            l.v687 = ((l.v685.wrapping_add(16_i64)) as u64);
            l.v688 = (((l.v687 as i64).wrapping_sub(6_i64)) as u64);
            return Some(if ((l.v687 as i64) >= 6_i64) { 2082 } else { 2083 });
        }
        2082 => {
            l.v687 = (6_i64 as u64);
            return Some(2083);
        }
        2083 => {
            l.v689 = ((l.v688 as i64).wrapping_neg());
            l.v690 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v685.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v690 as i64) != 0_i64) { 2084 } else { 2085 });
        }
        2084 => {
            l.v689 = (l.v690 as i64);
            return Some(2085);
        }
        2085 => {
            l.v691 = (((if (l.v689 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v689 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v7 = (l.v7 as i64).wrapping_add(1_i64) as i64;
            l.v6 = (l.v6 as i64).wrapping_sub(24_i64);
            l.v685 = l.v686;
            return Some(if ((l.v691 as i64) == 1_i64) { 2078 } else { 2086 });
        }
        2086 => {
            return Some(if ((l.v691 as i64) == 0_i64) { 2087 } else { 2091 });
        }
        2087 => {
            l.v6 = l.v1242;
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v1242);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v1214);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v7);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), l.v1271);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            l.v7 = (l.v7 as i64).wrapping_mul(32_i64);
            l.v692 = ((l.v1242.wrapping_add(l.v7)) as i128);
            let _ = ((l.s2.wrapping_add(16_i64)), (l.v1242.wrapping_add((l.v7.wrapping_add(16_i64)))));
            let _ = (l.s2, (l.v692 as i64));
            let _ = qmemcpy(&[(l.v1242.wrapping_add(l.v7)), l.v1278, 32_i64]);
            return Some(if ((l.s2.wrapping_add(0_i64)) != 255_i64) { 2088 } else { 2089 });
        }
        2088 => {
            let _ = sub_cd6a26(&[0_i64]);
            return Some(2089);
        }
        2089 => {
            return Some(2100);
        }
        2090 => {
            return Some(2091);
        }
        2091 => {
            return Some(2092);
        }
        2092 => {
            return Some(if (l.v1214 != 0_i64) { 2093 } else { 2095 });
        }
        2093 => {
            l.v1214 = (l.v1214 as i64).wrapping_sub(1_i64) as i64;
            l.v684 = (l.v1242.wrapping_add(((8_i64.wrapping_mul(l.v7)).wrapping_add(632_i64))));
            return Some(2076);
        }
        2094 => {
            return Some(2095);
        }
        2095 => {
            return Some(2097);
        }
        2096 => {
            return Some(2076);
        }
        2097 => {
            let _ = ((l.ptr.wrapping_add(2_i64)), l.v1242);
            let _ = (((l.ptr.wrapping_add(3_i64)).wrapping_add(0_i64)), l.v7);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v8);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 6_i64);
            l.v694 = l.v1271;
            l.v693 = 3_i64;
            return Some(2099);
        }
        2098 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v8);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v1271);
            l.v693 = 4_i64;
            l.v694 = 0_i64;
            return Some(2099);
        }
        2099 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(l.v693)), l.v694);
            let _ = sub_eaf5da(&[0_i64, 0_i64, 0_i64]);
            return Some(2100);
        }
        2100 => {
            let _ = qmemcpy(&[(l.s2.wrapping_add(7_i64)), l.v1271, 24_i64]);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 5_i64);
            let _ = qmemcpy(&[((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.s2, 31_i64]);
            l.v11 = l.ptr;
            let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) });
            let _ = sub_cd6a26(&[0_i64]);
            return Some(2106);
        }
        2101 => {
            return Some(2102);
        }
        2102 => {
            return Some(2103);
        }
        2103 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(3260);
        }
        2104 => {
            return Some(2105);
        }
        2105 => {
            return Some(2106);
        }
        2106 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 5_i64) { 2107 } else { 2109 });
        }
        2107 => {
            return Some(3570);
        }
        2108 => {
            return Some(2109);
        }
        2109 => {
            l.v8 = (0_i64.wrapping_add(1_i64));
            return Some(if ((0_i64.wrapping_add(1_i64)) == 0_i64) { 2110 } else { 2112 });
        }
        2110 => {
            return Some(2308);
        }
        2111 => {
            return Some(2112);
        }
        2112 => {
            l.v1215 = (0_i64.wrapping_add(2_i64));
            l.v7 = 0_i64;
            return Some(2113);
        }
        2113 => {
            l.v695 = (l.v8.wrapping_add(360_i64));
            l.v1243 = (l.v8.wrapping_add(626_i64));
            l.v11 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v1243))));
            l.v9 = -1_i64;
            return Some(2114);
        }
        2114 => {
            return Some(if (l.v11 == 0_i64) { 2115 } else { 2121 });
        }
        2115 => {
            l.v9 = l.v1243;
            return Some(2116);
        }
        2116 => {
            l.v574 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v574 as i64) != 0_i64) { 2117 } else { 2119 });
        }
        2117 => {
            return Some(2308);
        }
        2118 => {
            return Some(2119);
        }
        2119 => {
            l.v8 = (l.v8.wrapping_add(((8_i64.wrapping_mul(l.v9)).wrapping_add(632_i64))));
            return Some(2113);
        }
        _ => None,
    }
}

// split-helper 54/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=2120..2160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part53(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2120 => {
            return Some(2121);
        }
        2121 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v6 = (l.v695.wrapping_add(24_i64));
            l.v696 = ((l.v695.wrapping_add(16_i64)) as u64);
            l.v697 = (((l.v696 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v696 as i64) >= 4_i64) { 2122 } else { 2123 });
        }
        2122 => {
            l.v696 = (4_i64 as u64);
            return Some(2123);
        }
        2123 => {
            l.v698 = ((l.v697 as i64).wrapping_neg());
            l.v699 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v695.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v699 as i64) != 0_i64) { 2124 } else { 2125 });
        }
        2124 => {
            l.v698 = (l.v699 as i64);
            return Some(2125);
        }
        2125 => {
            l.v701 = (((if (l.v698 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v698 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v9 = (l.v9 as i64).wrapping_add(1_i64) as i64;
            l.v11 = (l.v11 as i64).wrapping_sub(24_i64);
            l.v695 = l.v6;
            return Some(if ((l.v701 as i64) == 1_i64) { 2114 } else { 2126 });
        }
        2126 => {
            return Some(if ((l.v701 as i64) != 0_i64) { 2127 } else { 2129 });
        }
        2127 => {
            return Some(2116);
        }
        2128 => {
            return Some(2129);
        }
        2129 => {
            l.v9 = (l.v9 as i64).wrapping_mul(32_i64);
            l.v8 = (l.v8 as i64).wrapping_add(l.v9);
            l.j = (l.v8 as i32);
            return Some(2130);
        }
        2130 => {
            return Some(if ((l.j as i64) == 4_i64) { 2131 } else { 2136 });
        }
        2131 => {
            return Some(if ((l.v8.wrapping_add(24_i64)) != 1_i64) { 2133 } else { 2135 });
        }
        2132 => {
            l.j = (l.v8 as i32);
            return Some(2130);
        }
        2133 => {
            return Some(2308);
        }
        2134 => {
            return Some(2135);
        }
        2135 => {
            l.v8 = (l.v8.wrapping_add(16_i64));
            return Some(2130);
        }
        2136 => {
            return Some(match (l.j as i64) {
                0_i64 => 2138, /* unrecovered variant at 0x863ca0 */
                5_i64 => 2139, /* unrecovered variant at 0x863ca0 */
                1_i64 => 2141, /* unrecovered variant at 0x863ca0 */
                2_i64 => 2143, /* unrecovered variant at 0x863ca0 */
                3_i64 => 2151, /* unrecovered variant at 0x863ca0 */
                _ => 2173, /* unrecovered default arm at 0x863ca0 */
            });
        }
        2137 => {
            return Some(2138);
        }
        2138 => {
            return Some(2139);
        }
        2139 => {
            return Some(2308);
        }
        2140 => {
            return Some(2141);
        }
        2141 => {
            l.v703 = ((l.v8.wrapping_add(1_i64)) as f64);
            return Some(2152);
        }
        2142 => {
            return Some(2143);
        }
        2143 => {
            l.v704 = (l.v8.wrapping_add(8_i64));
            return Some(if (l.v704 != 0_i64) { 2144 } else { 2148 });
        }
        2144 => {
            return Some(if (l.v704 == 1_i64) { 2145 } else { 2146 });
        }
        2145 => {
            l.v703 = ((l.v8.wrapping_add(16_i64)) as f64);
            return Some(2147);
        }
        2146 => {
            l.v703 = ((l.v8.wrapping_add(16_i64)) as f64);
            return Some(2147);
        }
        2147 => {
            return Some(2149);
        }
        2148 => {
            l.v705 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v8.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v703 = (((_mm_unpackhi_pd(&[(l.v705 as i64), (l.v705 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v705 as i64).wrapping_add(0_i64)))) as f64);
            return Some(2149);
        }
        2149 => {
            return Some(2152);
        }
        2150 => {
            return Some(2151);
        }
        2151 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v703 = (sub_a05bb0(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v8.wrapping_add(16_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v8.wrapping_add(24_i64))]); 0_i64 }), 0_i64]) as f64);
            return Some(2152);
        }
        2152 => {
            return Some(if ((l.v703 as i64) <= ((0.0_f64).to_bits() as i64)) { 2153 } else { 2155 });
        }
        2153 => {
            return Some(2308);
        }
        2154 => {
            return Some(2155);
        }
        2155 => {
            let _ = ((l.v1271.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v1271.wrapping_add(2_i64)), 0_i64);
            l.v706 = malloc(&[0_i64]);
            return Some(if (l.v706 == 0_i64) { 2156 } else { 2158 });
        }
        2156 => {
            return Some(2103);
        }
        2157 => {
            return Some(2158);
        }
        2158 => {
            l.v7 = l.v706;
            let _ = (l.v706, 1835365481_i64);
            l.v707 = malloc(&[0_i64]);
            return Some(if (l.v707 == 0_i64) { 2159 } else { 2161 });
        }
        2159 => {
            return Some(3029);
        }
        _ => None,
    }
}

// split-helper 55/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=2160..2200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part54(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaf5da = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2160 => {
            return Some(2161);
        }
        2161 => {
            let _ = ((l.v707.wrapping_add(2_i64)), 112_i64);
            let _ = (l.v707, 28770_i64);
            let _ = ((((l.v1278.wrapping_add(0_i64)) as u8) as i64), 3_i64);
            let _ = ((l.v1278.wrapping_add(1_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = ((l.v1278.wrapping_add(2_i64)), l.v707);
            let _ = ((l.v1278.wrapping_add(3_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 4_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v7);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 4_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v1271);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = sub_eaf5da(&[0_i64, 0_i64, 0_i64]);
            l.v708 = malloc(&[0_i64]);
            return Some(if (l.v708 == 0_i64) { 2162 } else { 2164 });
        }
        2162 => {
            return Some(3261);
        }
        2163 => {
            return Some(2164);
        }
        2164 => {
            l.v8 = l.v708;
            let _ = (l.v708, 8104636957804424294_i64);
            let _ = ((l.v708.wrapping_add(8_i64)), 101_i64);
            l.v709 = malloc(&[0_i64]);
            return Some(if (l.v709 == 0_i64) { 2165 } else { 2167 });
        }
        2165 => {
            return Some(3237);
        }
        2166 => {
            return Some(2167);
        }
        2167 => {
            let _ = ((l.v709.wrapping_add(2_i64)), 25955_i64);
            let _ = (l.v709, 1920298867_i64);
            let _ = ((((l.v1278.wrapping_add(0_i64)) as u8) as i64), 3_i64);
            let _ = ((l.v1278.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v1278.wrapping_add(2_i64)), l.v709);
            let _ = ((l.v1278.wrapping_add(3_i64)), 0_i64);
            l.v710 = (l.v1271.wrapping_add(0_i64));
            return Some(if ((l.v1271.wrapping_add(0_i64)) == 0_i64) { 2168 } else { 2171 });
        }
        2168 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 9_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v8);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 9_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v1271);
            l.v718 = 4_i64;
            l.v719 = 0_i64;
            return Some(2169);
        }
        2169 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(l.v718)), l.v719);
            let _ = sub_eaf5da(&[0_i64, 0_i64, 0_i64]);
            return Some(2193);
        }
        2170 => {
            return Some(2171);
        }
        2171 => {
            l.v1244 = (l.v1271.wrapping_add(1_i64));
            l.v6 = 9_i64;
            return Some(2173);
        }
        2172 => {
            return Some(2173);
        }
        2173 => {
            return Some(2174);
        }
        2174 => {
            l.v711 = (l.v710.wrapping_add(360_i64));
            l.v1216 = l.v710;
            let _ = (((l.v1270 as i64).wrapping_add(0_i64)), (l.v710.wrapping_add(626_i64)));
            l.v9 = (3_i64.wrapping_mul((8_i64.wrapping_mul(((l.v1270 as i64).wrapping_add(0_i64))))));
            l.v7 = -1_i64;
            return Some(2175);
        }
        2175 => {
            return Some(if (l.v9 == 0_i64) { 2176 } else { 2182 });
        }
        2176 => {
            l.v7 = ((l.v1270 as i64).wrapping_add(0_i64));
            return Some(2177);
        }
        2177 => {
            return Some(if (l.v1244 == 0_i64) { 2178 } else { 2180 });
        }
        2178 => {
            let _ = ((l.ptr.wrapping_add(2_i64)), l.v1216);
            let _ = (((l.ptr.wrapping_add(3_i64)).wrapping_add(0_i64)), l.v7);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 9_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v8);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 9_i64);
            l.v718 = 3_i64;
            l.v719 = l.v1271;
            return Some(2169);
        }
        2179 => {
            return Some(2180);
        }
        2180 => {
            l.v1244 = (l.v1244 as i64).wrapping_sub(1_i64) as i64;
            l.v710 = (l.v1216.wrapping_add(((8_i64.wrapping_mul(l.v7)).wrapping_add(632_i64))));
            return Some(2174);
        }
        2181 => {
            return Some(2182);
        }
        2182 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v11 = (l.v711.wrapping_add(24_i64));
            l.v712 = ((l.v711.wrapping_add(16_i64)) as u64);
            l.v713 = (((l.v712 as i64).wrapping_sub(9_i64)) as u64);
            return Some(if ((l.v712 as i64) >= 9_i64) { 2183 } else { 2184 });
        }
        2183 => {
            l.v712 = (9_i64 as u64);
            return Some(2184);
        }
        2184 => {
            l.v714 = ((l.v713 as i64).wrapping_neg());
            l.v715 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v711.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v715 as i64) != 0_i64) { 2185 } else { 2186 });
        }
        2185 => {
            l.v714 = (l.v715 as i64);
            return Some(2186);
        }
        2186 => {
            l.v716 = (((if (l.v714 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v714 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v7 = (l.v7 as i64).wrapping_add(1_i64) as i64;
            l.v9 = (l.v9 as i64).wrapping_sub(24_i64);
            l.v711 = l.v11;
            return Some(if ((l.v716 as i64) == 1_i64) { 2175 } else { 2187 });
        }
        2187 => {
            return Some(if ((l.v716 as i64) != 0_i64) { 2188 } else { 2190 });
        }
        2188 => {
            return Some(2177);
        }
        2189 => {
            return Some(2190);
        }
        2190 => {
            l.v6 = l.v1216;
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v1216);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v1244);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v7);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), l.v1271);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            l.v7 = (l.v7 as i64).wrapping_mul(32_i64);
            l.v717 = ((l.v1216.wrapping_add(l.v7)) as i128);
            let _ = ((l.s2.wrapping_add(16_i64)), (l.v1216.wrapping_add((l.v7.wrapping_add(16_i64)))));
            let _ = (l.s2, (l.v717 as i64));
            let _ = qmemcpy(&[(l.v1216.wrapping_add(l.v7)), l.v1278, 32_i64]);
            return Some(if ((l.s2.wrapping_add(0_i64)) != 255_i64) { 2191 } else { 2192 });
        }
        2191 => {
            let _ = sub_cd6a26(&[0_i64]);
            return Some(2192);
        }
        2192 => {
            return Some(2193);
        }
        2193 => {
            l.v720 = malloc(&[0_i64]);
            return Some(if (l.v720 == 0_i64) { 2194 } else { 2196 });
        }
        2194 => {
            return Some(3237);
        }
        2195 => {
            return Some(2196);
        }
        2196 => {
            l.v8 = l.v720;
            let _ = ((l.v720.wrapping_add(2_i64)), 29806_i64);
            let _ = (l.v720, 1970236769_i64);
            return Some(if (((0_i64.wrapping_add(0_i64)) != 5_i64) || ({ let _ = ({ l.v721 = (0_i64.wrapping_add(1_i64)); (l.v721 as i64) }); ((0_i64.wrapping_add(1_i64)) == 0_i64) })) { 2197 } else { 2200 });
        }
        2197 => {
            return Some(2198);
        }
        2198 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            return Some(2219);
        }
        2199 => {
            return Some(2200);
        }
        _ => None,
    }
}

// split-helper 56/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=2200..2240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part55(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ed176d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2200 => {
            l.v1217 = (0_i64.wrapping_add(2_i64));
            l.v7 = 0_i64;
            return Some(2201);
        }
        2201 => {
            l.v722 = (l.v721.wrapping_add(360_i64));
            l.v1245 = l.v721;
            let _ = (((l.v1270 as i64).wrapping_add(0_i64)), (l.v721.wrapping_add(626_i64)));
            l.v11 = (3_i64.wrapping_mul((8_i64.wrapping_mul(((l.v1270 as i64).wrapping_add(0_i64))))));
            l.v9 = -1_i64;
            return Some(2202);
        }
        2202 => {
            return Some(if (l.v11 == 0_i64) { 2203 } else { 2209 });
        }
        2203 => {
            l.v9 = ((l.v1270 as i64).wrapping_add(0_i64));
            return Some(2204);
        }
        2204 => {
            return Some(if (l.v1217 == 0_i64) { 2205 } else { 2207 });
        }
        2205 => {
            return Some(2198);
        }
        2206 => {
            return Some(2207);
        }
        2207 => {
            l.v1217 = (l.v1217 as i64).wrapping_sub(1_i64) as i64;
            l.v721 = (l.v1245.wrapping_add(((8_i64.wrapping_mul(l.v9)).wrapping_add(632_i64))));
            return Some(2201);
        }
        2208 => {
            return Some(2209);
        }
        2209 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v723 = (l.v722.wrapping_add(24_i64));
            l.v724 = ((l.v722.wrapping_add(16_i64)) as u64);
            l.v725 = (((l.v724 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v724 as i64) >= 4_i64) { 2210 } else { 2211 });
        }
        2210 => {
            l.v724 = (4_i64 as u64);
            return Some(2211);
        }
        2211 => {
            l.v6 = ((l.v725 as i64).wrapping_neg());
            l.v726 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v722.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v726 as i64) != 0_i64) { 2212 } else { 2213 });
        }
        2212 => {
            l.v6 = (l.v726 as i64);
            return Some(2213);
        }
        2213 => {
            l.v727 = (((if (l.v6 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v6 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v9 = (l.v9 as i64).wrapping_add(1_i64) as i64;
            l.v11 = (l.v11 as i64).wrapping_sub(24_i64);
            l.v722 = l.v723;
            return Some(if ((l.v727 as i64) == 1_i64) { 2202 } else { 2214 });
        }
        2214 => {
            return Some(if ((l.v727 as i64) != 0_i64) { 2215 } else { 2217 });
        }
        2215 => {
            return Some(2204);
        }
        2216 => {
            return Some(2217);
        }
        2217 => {
            l.v9 = (l.v9 as i64).wrapping_mul(32_i64);
            let _ = sub_ed176d(&[0_i64, (0_i64.wrapping_add(l.v1245))]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 2218 } else { 3574 });
        }
        2218 => {
            return Some(2219);
        }
        2219 => {
            let _ = qmemcpy(&[l.v1278, l.ptr, 32_i64]);
            l.v728 = (l.v1271.wrapping_add(0_i64));
            return Some(if ((l.v1271.wrapping_add(0_i64)) != 0_i64) { 2220 } else { 2243 });
        }
        2220 => {
            l.v1246 = (l.v1271.wrapping_add(1_i64));
            l.v6 = 6_i64;
            return Some(2221);
        }
        2221 => {
            return Some(if (2_i64 != 0_i64) { 2222 } else { 2242 });
        }
        2222 => {
            l.v729 = (l.v728.wrapping_add(360_i64));
            l.v1218 = l.v728;
            let _ = (((l.v1270 as i64).wrapping_add(0_i64)), (l.v728.wrapping_add(626_i64)));
            l.v9 = (3_i64.wrapping_mul((8_i64.wrapping_mul(((l.v1270 as i64).wrapping_add(0_i64))))));
            l.v730 = -1_i64;
            return Some(2223);
        }
        2223 => {
            return Some(if (l.v9 == 0_i64) { 2224 } else { 2226 });
        }
        2224 => {
            l.v730 = ((l.v1270 as i64).wrapping_add(0_i64));
            return Some(2237);
        }
        2225 => {
            return Some(2226);
        }
        2226 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v11 = (l.v729.wrapping_add(24_i64));
            l.v731 = ((l.v729.wrapping_add(16_i64)) as u64);
            l.v732 = (((l.v731 as i64).wrapping_sub(6_i64)) as u64);
            return Some(if ((l.v731 as i64) >= 6_i64) { 2227 } else { 2228 });
        }
        2227 => {
            l.v731 = (6_i64 as u64);
            return Some(2228);
        }
        2228 => {
            l.v7 = ((l.v732 as i64).wrapping_neg());
            l.v733 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v729.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v733 as i64) != 0_i64) { 2229 } else { 2230 });
        }
        2229 => {
            l.v7 = (l.v733 as i64);
            return Some(2230);
        }
        2230 => {
            l.v734 = (((if (l.v7 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v7 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v730 = (l.v730 as i64).wrapping_add(1_i64) as i64;
            l.v9 = (l.v9 as i64).wrapping_sub(24_i64);
            l.v729 = l.v11;
            return Some(if ((l.v734 as i64) == 1_i64) { 2223 } else { 2231 });
        }
        2231 => {
            return Some(if ((l.v734 as i64) == 0_i64) { 2232 } else { 2236 });
        }
        2232 => {
            l.v6 = l.v1218;
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v1218);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v1246);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v730);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), l.v1271);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            l.v735 = (32_i64.wrapping_mul(l.v730));
            l.v736 = ((l.v1218.wrapping_add(l.v735)) as i128);
            let _ = ((l.s2.wrapping_add(16_i64)), (l.v1218.wrapping_add((l.v735.wrapping_add(16_i64)))));
            let _ = (l.s2, (l.v736 as i64));
            let _ = qmemcpy(&[(l.v1218.wrapping_add(l.v735)), l.v1278, 32_i64]);
            return Some(if ((l.s2.wrapping_add(0_i64)) != 255_i64) { 2233 } else { 2234 });
        }
        2233 => {
            let _ = sub_cd6a26(&[0_i64]);
            return Some(2234);
        }
        2234 => {
            return Some(2245);
        }
        2235 => {
            return Some(2236);
        }
        2236 => {
            return Some(2237);
        }
        2237 => {
            return Some(if (l.v1246 != 0_i64) { 2238 } else { 2240 });
        }
        2238 => {
            l.v1246 = (l.v1246 as i64).wrapping_sub(1_i64) as i64;
            l.v728 = (l.v1218.wrapping_add(((8_i64.wrapping_mul(l.v730)).wrapping_add(632_i64))));
            return Some(2221);
        }
        2239 => {
            return Some(2240);
        }
        _ => None,
    }
}

// split-helper 57/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=2240..2280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part56(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaf5da = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2240 => {
            return Some(2242);
        }
        2241 => {
            return Some(2221);
        }
        2242 => {
            let _ = ((l.ptr.wrapping_add(2_i64)), l.v1218);
            let _ = (((l.ptr.wrapping_add(3_i64)).wrapping_add(0_i64)), l.v730);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v8);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 6_i64);
            l.v738 = l.v1271;
            l.v737 = 3_i64;
            return Some(2244);
        }
        2243 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v8);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v1271);
            l.v737 = 4_i64;
            l.v738 = 0_i64;
            return Some(2244);
        }
        2244 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(l.v737)), l.v738);
            let _ = sub_eaf5da(&[0_i64, 0_i64, 0_i64]);
            return Some(2245);
        }
        2245 => {
            l.v739 = malloc(&[0_i64]);
            return Some(if (l.v739 == 0_i64) { 2246 } else { 2248 });
        }
        2246 => {
            return Some(3263);
        }
        2247 => {
            return Some(2248);
        }
        2248 => {
            l.v8 = l.v739;
            let _ = qmemcpy(&[l.v739, ("item_context".as_ptr() as i64), 12_i64]);
            l.v740 = malloc(&[0_i64]);
            return Some(if (l.v740 == 0_i64) { 2249 } else { 2251 });
        }
        2249 => {
            return Some(3256);
        }
        2250 => {
            return Some(2251);
        }
        2251 => {
            let _ = ((l.v740.wrapping_add(4_i64)), 115_i64);
            let _ = (l.v740, 1970171746_i64);
            let _ = ((((l.v1278.wrapping_add(0_i64)) as u8) as i64), 3_i64);
            let _ = ((l.v1278.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v1278.wrapping_add(2_i64)), l.v740);
            let _ = ((l.v1278.wrapping_add(3_i64)), 0_i64);
            l.v741 = (l.v1271.wrapping_add(0_i64));
            return Some(if ((l.v1271.wrapping_add(0_i64)) != 0_i64) { 2252 } else { 2275 });
        }
        2252 => {
            l.v1219 = (l.v1271.wrapping_add(1_i64));
            l.v6 = 12_i64;
            return Some(2253);
        }
        2253 => {
            return Some(if (2_i64 != 0_i64) { 2254 } else { 2274 });
        }
        2254 => {
            l.v742 = (l.v741.wrapping_add(360_i64));
            l.v1247 = l.v741;
            let _ = (((l.v1270 as i64).wrapping_add(0_i64)), (l.v741.wrapping_add(626_i64)));
            l.v9 = (3_i64.wrapping_mul((8_i64.wrapping_mul(((l.v1270 as i64).wrapping_add(0_i64))))));
            l.v743 = -1_i64;
            return Some(2255);
        }
        2255 => {
            return Some(if (l.v9 == 0_i64) { 2256 } else { 2258 });
        }
        2256 => {
            l.v743 = ((l.v1270 as i64).wrapping_add(0_i64));
            return Some(2269);
        }
        2257 => {
            return Some(2258);
        }
        2258 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v11 = (l.v742.wrapping_add(24_i64));
            l.v744 = ((l.v742.wrapping_add(16_i64)) as u64);
            l.v745 = (((l.v744 as i64).wrapping_sub(12_i64)) as u64);
            return Some(if ((l.v744 as i64) >= 12_i64) { 2259 } else { 2260 });
        }
        2259 => {
            l.v744 = (12_i64 as u64);
            return Some(2260);
        }
        2260 => {
            l.v7 = ((l.v745 as i64).wrapping_neg());
            l.v746 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v742.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v746 as i64) != 0_i64) { 2261 } else { 2262 });
        }
        2261 => {
            l.v7 = (l.v746 as i64);
            return Some(2262);
        }
        2262 => {
            l.v747 = (((if (l.v7 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v7 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v743 = (l.v743 as i64).wrapping_add(1_i64) as i64;
            l.v9 = (l.v9 as i64).wrapping_sub(24_i64);
            l.v742 = l.v11;
            return Some(if ((l.v747 as i64) == 1_i64) { 2255 } else { 2263 });
        }
        2263 => {
            return Some(if ((l.v747 as i64) == 0_i64) { 2264 } else { 2268 });
        }
        2264 => {
            l.v6 = l.v1247;
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v1247);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v1219);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v743);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), l.v1271);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            l.v748 = (32_i64.wrapping_mul(l.v743));
            l.v749 = ((l.v1247.wrapping_add(l.v748)) as i128);
            let _ = ((l.s2.wrapping_add(16_i64)), (l.v1247.wrapping_add((l.v748.wrapping_add(16_i64)))));
            let _ = (l.s2, (l.v749 as i64));
            let _ = qmemcpy(&[(l.v1247.wrapping_add(l.v748)), l.v1278, 32_i64]);
            return Some(if ((l.s2.wrapping_add(0_i64)) != 255_i64) { 2265 } else { 2266 });
        }
        2265 => {
            let _ = sub_cd6a26(&[0_i64]);
            return Some(2266);
        }
        2266 => {
            return Some(2277);
        }
        2267 => {
            return Some(2268);
        }
        2268 => {
            return Some(2269);
        }
        2269 => {
            return Some(if (l.v1219 != 0_i64) { 2270 } else { 2272 });
        }
        2270 => {
            l.v1219 = (l.v1219 as i64).wrapping_sub(1_i64) as i64;
            l.v741 = (l.v1247.wrapping_add(((8_i64.wrapping_mul(l.v743)).wrapping_add(632_i64))));
            return Some(2253);
        }
        2271 => {
            return Some(2272);
        }
        2272 => {
            return Some(2274);
        }
        2273 => {
            return Some(2253);
        }
        2274 => {
            let _ = ((l.ptr.wrapping_add(2_i64)), l.v1247);
            let _ = (((l.ptr.wrapping_add(3_i64)).wrapping_add(0_i64)), l.v743);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 12_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v8);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 12_i64);
            l.v751 = l.v1271;
            l.v750 = 3_i64;
            return Some(2276);
        }
        2275 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 12_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v8);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 12_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v1271);
            l.v750 = 4_i64;
            l.v751 = 0_i64;
            return Some(2276);
        }
        2276 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(l.v750)), l.v751);
            let _ = sub_eaf5da(&[0_i64, 0_i64, 0_i64]);
            return Some(2277);
        }
        2277 => {
            l.v752 = malloc(&[0_i64]);
            return Some(if (l.v752 == 0_i64) { 2278 } else { 2280 });
        }
        2278 => {
            return Some(3237);
        }
        2279 => {
            return Some(2280);
        }
        _ => None,
    }
}

// split-helper 58/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=2280..2320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part57(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaf5da = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ed176d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2280 => {
            l.v8 = l.v752;
            let _ = ((l.v752.wrapping_add(2_i64)), 29797_i64);
            let _ = (l.v752, 1819042167_i64);
            let _ = sub_ed176d(&[0_i64, 0_i64]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 2281 } else { 3573 });
        }
        2281 => {
            let _ = qmemcpy(&[l.v1278, l.ptr, 32_i64]);
            l.v753 = (l.v1271.wrapping_add(0_i64));
            return Some(if ((l.v1271.wrapping_add(0_i64)) != 0_i64) { 2282 } else { 2305 });
        }
        2282 => {
            l.v1220 = (l.v1271.wrapping_add(1_i64));
            l.v6 = 6_i64;
            return Some(2283);
        }
        2283 => {
            return Some(if (2_i64 != 0_i64) { 2284 } else { 2304 });
        }
        2284 => {
            l.v754 = (l.v753.wrapping_add(360_i64));
            l.v1248 = l.v753;
            let _ = (((l.v1270 as i64).wrapping_add(0_i64)), (l.v753.wrapping_add(626_i64)));
            l.v9 = (3_i64.wrapping_mul((8_i64.wrapping_mul(((l.v1270 as i64).wrapping_add(0_i64))))));
            l.v755 = -1_i64;
            return Some(2285);
        }
        2285 => {
            return Some(if (l.v9 == 0_i64) { 2286 } else { 2288 });
        }
        2286 => {
            l.v755 = ((l.v1270 as i64).wrapping_add(0_i64));
            return Some(2299);
        }
        2287 => {
            return Some(2288);
        }
        2288 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v756 = (l.v754.wrapping_add(24_i64));
            l.v757 = ((l.v754.wrapping_add(16_i64)) as u64);
            l.v758 = (((l.v757 as i64).wrapping_sub(6_i64)) as u64);
            return Some(if ((l.v757 as i64) >= 6_i64) { 2289 } else { 2290 });
        }
        2289 => {
            l.v757 = (6_i64 as u64);
            return Some(2290);
        }
        2290 => {
            l.v7 = ((l.v758 as i64).wrapping_neg());
            l.v759 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v754.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v759 as i64) != 0_i64) { 2291 } else { 2292 });
        }
        2291 => {
            l.v7 = (l.v759 as i64);
            return Some(2292);
        }
        2292 => {
            l.v760 = (((if (l.v7 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v7 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v755 = (l.v755 as i64).wrapping_add(1_i64) as i64;
            l.v9 = (l.v9 as i64).wrapping_sub(24_i64);
            l.v754 = l.v756;
            return Some(if ((l.v760 as i64) == 1_i64) { 2285 } else { 2293 });
        }
        2293 => {
            return Some(if ((l.v760 as i64) == 0_i64) { 2294 } else { 2298 });
        }
        2294 => {
            l.v6 = l.v1248;
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v1248);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v1220);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v755);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), l.v1271);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            l.v761 = (32_i64.wrapping_mul(l.v755));
            l.v762 = ((l.v1248.wrapping_add(l.v761)) as i128);
            let _ = ((l.s2.wrapping_add(16_i64)), (l.v1248.wrapping_add((l.v761.wrapping_add(16_i64)))));
            let _ = (l.s2, (l.v762 as i64));
            let _ = qmemcpy(&[(l.v1248.wrapping_add(l.v761)), l.v1278, 32_i64]);
            return Some(if ((l.s2.wrapping_add(0_i64)) != 255_i64) { 2295 } else { 2296 });
        }
        2295 => {
            let _ = sub_cd6a26(&[0_i64]);
            return Some(2296);
        }
        2296 => {
            return Some(2307);
        }
        2297 => {
            return Some(2298);
        }
        2298 => {
            return Some(2299);
        }
        2299 => {
            return Some(if (l.v1220 != 0_i64) { 2300 } else { 2302 });
        }
        2300 => {
            l.v1220 = (l.v1220 as i64).wrapping_sub(1_i64) as i64;
            l.v753 = (l.v1248.wrapping_add(((8_i64.wrapping_mul(l.v755)).wrapping_add(632_i64))));
            return Some(2283);
        }
        2301 => {
            return Some(2302);
        }
        2302 => {
            return Some(2304);
        }
        2303 => {
            return Some(2283);
        }
        2304 => {
            let _ = ((l.ptr.wrapping_add(2_i64)), l.v1248);
            let _ = (((l.ptr.wrapping_add(3_i64)).wrapping_add(0_i64)), l.v755);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v8);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 6_i64);
            l.v764 = l.v1271;
            l.v763 = 3_i64;
            return Some(2306);
        }
        2305 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v8);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v1271);
            l.v763 = 4_i64;
            l.v764 = 0_i64;
            return Some(2306);
        }
        2306 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(l.v763)), l.v764);
            let _ = sub_eaf5da(&[0_i64, 0_i64, 0_i64]);
            return Some(2307);
        }
        2307 => {
            let _ = qmemcpy(&[(l.s2.wrapping_add(7_i64)), l.v1271, 24_i64]);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 5_i64);
            let _ = qmemcpy(&[((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.s2, 31_i64]);
            l.v11 = l.ptr;
            let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) });
            let _ = sub_cd6a26(&[0_i64]);
            return Some(2308);
        }
        2308 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) == 5_i64) { 2309 } else { 3569 });
        }
        2309 => {
            l.v765 = (0_i64.wrapping_add(1_i64));
            l.v766 = (0_i64 as f64);
            return Some(if ((0_i64.wrapping_add(1_i64)) == 0_i64) { 2310 } else { 2312 });
        }
        2310 => {
            return Some(2367);
        }
        2311 => {
            return Some(2312);
        }
        2312 => {
            l.v1249 = (0_i64.wrapping_add(2_i64));
            l.v7 = 0_i64;
            return Some(2313);
        }
        2313 => {
            l.v767 = (l.v765.wrapping_add(360_i64));
            l.v1221 = (l.v765.wrapping_add(626_i64));
            l.v6 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v1221))));
            l.v768 = -1_i64;
            return Some(2314);
        }
        2314 => {
            return Some(if (l.v6 == 0_i64) { 2315 } else { 2321 });
        }
        2315 => {
            l.v768 = l.v1221;
            return Some(2316);
        }
        2316 => {
            return Some(if (l.v1249 == 0_i64) { 2317 } else { 2319 });
        }
        2317 => {
            return Some(2367);
        }
        2318 => {
            return Some(2319);
        }
        2319 => {
            l.v1249 = (l.v1249 as i64).wrapping_sub(1_i64) as i64;
            l.v765 = (l.v765.wrapping_add(((8_i64.wrapping_mul(l.v768)).wrapping_add(632_i64))));
            return Some(2313);
        }
        _ => None,
    }
}

// split-helper 59/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=2320..2360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part58(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2320 => {
            return Some(2321);
        }
        2321 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v8 = (l.v767.wrapping_add(24_i64));
            l.v769 = ((l.v767.wrapping_add(16_i64)) as u64);
            l.v770 = (((l.v769 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v769 as i64) >= 4_i64) { 2322 } else { 2323 });
        }
        2322 => {
            l.v769 = (4_i64 as u64);
            return Some(2323);
        }
        2323 => {
            l.v9 = ((l.v770 as i64).wrapping_neg());
            l.v771 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v767.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            l.v766 = (0_i64 as f64);
            return Some(if ((l.v771 as i64) != 0_i64) { 2324 } else { 2325 });
        }
        2324 => {
            l.v9 = (l.v771 as i64);
            return Some(2325);
        }
        2325 => {
            l.v772 = (((if (l.v9 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v9 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v768 = (l.v768 as i64).wrapping_add(1_i64) as i64;
            l.v6 = (l.v6 as i64).wrapping_sub(24_i64);
            l.v767 = l.v8;
            return Some(if ((l.v772 as i64) == 1_i64) { 2314 } else { 2326 });
        }
        2326 => {
            return Some(if ((l.v772 as i64) != 0_i64) { 2327 } else { 2329 });
        }
        2327 => {
            return Some(2316);
        }
        2328 => {
            return Some(2329);
        }
        2329 => {
            l.v11 = ((32_i64.wrapping_mul(l.v768)).wrapping_add(l.v765));
            l.v1224 = (((0.0_f64).to_bits() as i64) as f64);
            l.v796 = (l.v11 as i32);
            return Some(if ((l.v796 as i64) == 4_i64) { 2330 } else { 2344 });
        }
        2330 => {
            return Some(2331);
        }
        2331 => {
            return Some(if true { 2332 } else { 2339 });
        }
        2332 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v797 = (l.v11.wrapping_add(24_i64));
            return Some(if (l.v797 != 1_i64) { 2333 } else { 2335 });
        }
        2333 => {
            return Some(2339);
        }
        2334 => {
            return Some(2335);
        }
        2335 => {
            l.v11 = (l.v11.wrapping_add(16_i64));
            l.v796 = (l.v11 as i32);
            return Some(if ((l.v796 as i64) != 4_i64) { 2336 } else { 2338 });
        }
        2336 => {
            return Some(2345);
        }
        2337 => {
            return Some(2338);
        }
        2338 => {
            return Some(2331);
        }
        2339 => {
            return Some(if (l.v797 != 0_i64) { 2340 } else { 2343 });
        }
        2340 => {
            return Some(2341);
        }
        2341 => {
            l.v766 = (0_i64 as f64);
            return Some(2367);
        }
        2342 => {
            return Some(2343);
        }
        2343 => {
            return Some(2368);
        }
        2344 => {
            return Some(2345);
        }
        2345 => {
            return Some(match (l.v796 as i64) {
                0_i64 => 2347, /* unrecovered variant at 0x863ca0 */
                1_i64 => 2349, /* unrecovered variant at 0x863ca0 */
                2_i64 => 2351, /* unrecovered variant at 0x863ca0 */
                3_i64 => 2359, /* unrecovered variant at 0x863ca0 */
                5_i64 => 2364, /* unrecovered variant at 0x863ca0 */
                _ => 2366, /* unrecovered default arm at 0x863ca0 */
            });
        }
        2346 => {
            return Some(2347);
        }
        2347 => {
            return Some(2369);
        }
        2348 => {
            return Some(2349);
        }
        2349 => {
            l.v766 = ((l.v11.wrapping_add(1_i64)) as f64);
            return Some(2366);
        }
        2350 => {
            return Some(2351);
        }
        2351 => {
            l.v1087 = (l.v11.wrapping_add(8_i64));
            return Some(if (l.v1087 == 0_i64) { 2352 } else { 2354 });
        }
        2352 => {
            l.v1116 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v11.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v1224 = (((_mm_unpackhi_pd(&[(l.v1116 as i64), (l.v1116 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v1116 as i64).wrapping_add(0_i64)))) as f64);
            return Some(2369);
        }
        2353 => {
            return Some(2354);
        }
        2354 => {
            return Some(if (l.v1087 == 1_i64) { 2355 } else { 2356 });
        }
        2355 => {
            l.v766 = ((l.v11.wrapping_add(16_i64)) as f64);
            return Some(2357);
        }
        2356 => {
            l.v766 = ((l.v11.wrapping_add(16_i64)) as f64);
            return Some(2357);
        }
        2357 => {
            return Some(2366);
        }
        2358 => {
            return Some(2359);
        }
        2359 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v1224 = (sub_a05bb0(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v11.wrapping_add(16_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v11.wrapping_add(24_i64))]); 0_i64 }), 0_i64]) as f64);
            return Some(if ((0_i64.wrapping_add(0_i64)) == 5_i64) { 2360 } else { 2362 });
        }
        _ => None,
    }
}

// split-helper 60/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=2360..2400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part59(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2360 => {
            return Some(2369);
        }
        2361 => {
            return Some(2362);
        }
        2362 => {
            return Some(2545);
        }
        2363 => {
            return Some(2364);
        }
        2364 => {
            return Some(2341);
        }
        2365 => {
            return Some(2366);
        }
        2366 => {
            return Some(2367);
        }
        2367 => {
            l.v1224 = ((l.v766 as i64) as f64);
            return Some(2368);
        }
        2368 => {
            return Some(2369);
        }
        2369 => {
            l.v798 = (0_i64.wrapping_add(1_i64));
            l.v799 = (0_i64 as f64);
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 2370 } else { 2424 });
        }
        2370 => {
            l.v1251 = (0_i64.wrapping_add(2_i64));
            l.v7 = 0_i64;
            return Some(2371);
        }
        2371 => {
            l.v800 = (l.v798.wrapping_add(360_i64));
            let _ = (((l.v1270 as i64).wrapping_add(0_i64)), (l.v798.wrapping_add(626_i64)));
            l.v6 = (3_i64.wrapping_mul((8_i64.wrapping_mul(((l.v1270 as i64).wrapping_add(0_i64))))));
            l.v801 = -1_i64;
            return Some(2372);
        }
        2372 => {
            return Some(if (l.v6 == 0_i64) { 2373 } else { 2379 });
        }
        2373 => {
            l.v801 = ((l.v1270 as i64).wrapping_add(0_i64));
            return Some(2374);
        }
        2374 => {
            return Some(if (l.v1251 == 0_i64) { 2375 } else { 2377 });
        }
        2375 => {
            return Some(2425);
        }
        2376 => {
            return Some(2377);
        }
        2377 => {
            l.v1251 = (l.v1251 as i64).wrapping_sub(1_i64) as i64;
            l.v798 = (l.v798.wrapping_add(((8_i64.wrapping_mul(l.v801)).wrapping_add(632_i64))));
            return Some(2371);
        }
        2378 => {
            return Some(2379);
        }
        2379 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v8 = (l.v800.wrapping_add(24_i64));
            l.v802 = ((l.v800.wrapping_add(16_i64)) as u64);
            l.v803 = (((l.v802 as i64).wrapping_sub(2_i64)) as u64);
            return Some(if ((l.v802 as i64) >= 2_i64) { 2380 } else { 2381 });
        }
        2380 => {
            l.v802 = (2_i64 as u64);
            return Some(2381);
        }
        2381 => {
            l.v9 = ((l.v803 as i64).wrapping_neg());
            l.v804 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v800.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            l.v799 = (0_i64 as f64);
            return Some(if ((l.v804 as i64) != 0_i64) { 2382 } else { 2383 });
        }
        2382 => {
            l.v9 = (l.v804 as i64);
            return Some(2383);
        }
        2383 => {
            l.v806 = (((if (l.v9 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v9 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v801 = (l.v801 as i64).wrapping_add(1_i64) as i64;
            l.v6 = (l.v6 as i64).wrapping_sub(24_i64);
            l.v800 = l.v8;
            return Some(if ((l.v806 as i64) == 1_i64) { 2372 } else { 2384 });
        }
        2384 => {
            return Some(if ((l.v806 as i64) != 0_i64) { 2385 } else { 2387 });
        }
        2385 => {
            return Some(2374);
        }
        2386 => {
            return Some(2387);
        }
        2387 => {
            l.v11 = ((32_i64.wrapping_mul(l.v801)).wrapping_add(l.v798));
            l.v799 = (((0.0_f64).to_bits() as i64) as f64);
            l.v807 = (l.v11 as i32);
            return Some(if ((l.v807 as i64) != 4_i64) { 2388 } else { 2411 });
        }
        2388 => {
            return Some(2389);
        }
        2389 => {
            return Some(match (l.v807 as i64) {
                0_i64 => 2391, /* unrecovered variant at 0x863ca0 */
                1_i64 => 2393, /* unrecovered variant at 0x863ca0 */
                2_i64 => 2395, /* unrecovered variant at 0x863ca0 */
                3_i64 => 2403, /* unrecovered variant at 0x863ca0 */
                5_i64 => 2408, /* unrecovered variant at 0x863ca0 */
                _ => 2410, /* unrecovered default arm at 0x863ca0 */
            });
        }
        2390 => {
            return Some(2391);
        }
        2391 => {
            return Some(2425);
        }
        2392 => {
            return Some(2393);
        }
        2393 => {
            l.v799 = ((l.v11.wrapping_add(1_i64)) as f64);
            return Some(2425);
        }
        2394 => {
            return Some(2395);
        }
        2395 => {
            l.v1088 = (l.v11.wrapping_add(8_i64));
            return Some(if (l.v1088 != 0_i64) { 2396 } else { 2400 });
        }
        2396 => {
            return Some(if (l.v1088 == 1_i64) { 2397 } else { 2398 });
        }
        2397 => {
            l.v799 = ((l.v11.wrapping_add(16_i64)) as f64);
            return Some(2399);
        }
        2398 => {
            l.v799 = ((l.v11.wrapping_add(16_i64)) as f64);
            return Some(2399);
        }
        2399 => {
            return Some(2401);
        }
        _ => None,
    }
}

// split-helper 61/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=2400..2440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part60(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2400 => {
            l.v1117 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v11.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v799 = (((_mm_unpackhi_pd(&[(l.v1117 as i64), (l.v1117 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v1117 as i64).wrapping_add(0_i64)))) as f64);
            return Some(2401);
        }
        2401 => {
            return Some(2425);
        }
        2402 => {
            return Some(2403);
        }
        2403 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v1089 = (sub_a05bb0(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v11.wrapping_add(16_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v11.wrapping_add(24_i64))]); 0_i64 }), 0_i64]) as f64);
            l.v6 = (0_i64.wrapping_add(0_i64));
            l.v1222 = ((sub_1fa22b0(&[({ let _d = (l.v1089 as i64); if _d == 0 { 0_i64 } else { 0_i64.wrapping_div(_d) } })]).wrapping_add(((1.0_f64).to_bits() as i64))) as f64);
            l.v773 = (((l.v1275 as i64).wrapping_add(0_i64)) as u64);
            return Some(if (l.v6 == 5_i64) { 2404 } else { 2406 });
        }
        2404 => {
            return Some(2426);
        }
        2405 => {
            return Some(2406);
        }
        2406 => {
            return Some(3571);
        }
        2407 => {
            return Some(2408);
        }
        2408 => {
            return Some(2422);
        }
        2409 => {
            return Some(2410);
        }
        2410 => {
            return Some(2411);
        }
        2411 => {
            return Some(2412);
        }
        2412 => {
            return Some(if true { 2413 } else { 2420 });
        }
        2413 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v808 = (l.v11.wrapping_add(24_i64));
            return Some(if (l.v808 != 1_i64) { 2414 } else { 2416 });
        }
        2414 => {
            return Some(2420);
        }
        2415 => {
            return Some(2416);
        }
        2416 => {
            l.v11 = (l.v11.wrapping_add(16_i64));
            l.v807 = (l.v11 as i32);
            return Some(if ((l.v807 as i64) != 4_i64) { 2417 } else { 2419 });
        }
        2417 => {
            return Some(2389);
        }
        2418 => {
            return Some(2419);
        }
        2419 => {
            return Some(2412);
        }
        2420 => {
            return Some(if (l.v808 != 0_i64) { 2421 } else { 2423 });
        }
        2421 => {
            return Some(2422);
        }
        2422 => {
            l.v799 = (0_i64 as f64);
            return Some(2423);
        }
        2423 => {
            return Some(2424);
        }
        2424 => {
            return Some(2425);
        }
        2425 => {
            l.v1222 = ((sub_1fa22b0(&[({ let _d = (l.v799 as i64); if _d == 0 { 0_i64 } else { 0_i64.wrapping_div(_d) } })]).wrapping_add(((1.0_f64).to_bits() as i64))) as f64);
            return Some(2426);
        }
        2426 => {
            l.v809 = (0_i64.wrapping_add(1_i64));
            l.v774 = (0_i64 as f64);
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 2427 } else { 2482 });
        }
        2427 => {
            l.v1252 = (0_i64.wrapping_add(2_i64));
            l.v7 = 0_i64;
            return Some(2428);
        }
        2428 => {
            l.v810 = (l.v809.wrapping_add(360_i64));
            let _ = (((l.v1270 as i64).wrapping_add(0_i64)), (l.v809.wrapping_add(626_i64)));
            l.v6 = (3_i64.wrapping_mul((8_i64.wrapping_mul(((l.v1270 as i64).wrapping_add(0_i64))))));
            l.v811 = -1_i64;
            return Some(2429);
        }
        2429 => {
            return Some(if (l.v6 == 0_i64) { 2430 } else { 2436 });
        }
        2430 => {
            l.v811 = ((l.v1270 as i64).wrapping_add(0_i64));
            return Some(2431);
        }
        2431 => {
            return Some(if (l.v1252 == 0_i64) { 2432 } else { 2434 });
        }
        2432 => {
            return Some(2483);
        }
        2433 => {
            return Some(2434);
        }
        2434 => {
            l.v1252 = (l.v1252 as i64).wrapping_sub(1_i64) as i64;
            l.v809 = (l.v809.wrapping_add(((8_i64.wrapping_mul(l.v811)).wrapping_add(632_i64))));
            return Some(2428);
        }
        2435 => {
            return Some(2436);
        }
        2436 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v8 = (l.v810.wrapping_add(24_i64));
            l.v812 = ((l.v810.wrapping_add(16_i64)) as u64);
            l.v813 = (((l.v812 as i64).wrapping_sub(3_i64)) as u64);
            return Some(if ((l.v812 as i64) >= 3_i64) { 2437 } else { 2438 });
        }
        2437 => {
            l.v812 = (3_i64 as u64);
            return Some(2438);
        }
        2438 => {
            l.v9 = ((l.v813 as i64).wrapping_neg());
            l.v814 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v810.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            l.v774 = (0_i64 as f64);
            return Some(if ((l.v814 as i64) != 0_i64) { 2439 } else { 2440 });
        }
        2439 => {
            l.v9 = (l.v814 as i64);
            return Some(2440);
        }
        _ => None,
    }
}

// split-helper 62/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=2440..2480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part61(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2440 => {
            l.v815 = (((if (l.v9 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v9 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v811 = (l.v811 as i64).wrapping_add(1_i64) as i64;
            l.v6 = (l.v6 as i64).wrapping_sub(24_i64);
            l.v810 = l.v8;
            return Some(if ((l.v815 as i64) == 1_i64) { 2429 } else { 2441 });
        }
        2441 => {
            return Some(if ((l.v815 as i64) != 0_i64) { 2442 } else { 2444 });
        }
        2442 => {
            return Some(2431);
        }
        2443 => {
            return Some(2444);
        }
        2444 => {
            l.v11 = ((32_i64.wrapping_mul(l.v811)).wrapping_add(l.v809));
            l.v816 = (l.v11 as i32);
            return Some(if ((l.v816 as i64) == 4_i64) { 2445 } else { 2459 });
        }
        2445 => {
            return Some(2446);
        }
        2446 => {
            return Some(if true { 2447 } else { 2454 });
        }
        2447 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v817 = (l.v11.wrapping_add(24_i64));
            return Some(if (l.v817 != 1_i64) { 2448 } else { 2450 });
        }
        2448 => {
            return Some(2454);
        }
        2449 => {
            return Some(2450);
        }
        2450 => {
            l.v11 = (l.v11.wrapping_add(16_i64));
            l.v816 = (l.v11 as i32);
            return Some(if ((l.v816 as i64) != 4_i64) { 2451 } else { 2453 });
        }
        2451 => {
            return Some(2460);
        }
        2452 => {
            return Some(2453);
        }
        2453 => {
            return Some(2446);
        }
        2454 => {
            l.v774 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (l.v817 != 0_i64) { 2455 } else { 2457 });
        }
        2455 => {
            return Some(2456);
        }
        2456 => {
            l.v774 = (0_i64 as f64);
            return Some(2457);
        }
        2457 => {
            return Some(2483);
        }
        2458 => {
            return Some(2459);
        }
        2459 => {
            return Some(2460);
        }
        2460 => {
            l.v774 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(match (l.v816 as i64) {
                0_i64 => 2462, /* unrecovered variant at 0x863ca0 */
                1_i64 => 2464, /* unrecovered variant at 0x863ca0 */
                2_i64 => 2466, /* unrecovered variant at 0x863ca0 */
                3_i64 => 2474, /* unrecovered variant at 0x863ca0 */
                5_i64 => 2479, /* unrecovered variant at 0x863ca0 */
                _ => 2481, /* unrecovered default arm at 0x863ca0 */
            });
        }
        2461 => {
            return Some(2462);
        }
        2462 => {
            return Some(2483);
        }
        2463 => {
            return Some(2464);
        }
        2464 => {
            l.v774 = ((l.v11.wrapping_add(1_i64)) as f64);
            return Some(2483);
        }
        2465 => {
            return Some(2466);
        }
        2466 => {
            l.v1090 = (l.v11.wrapping_add(8_i64));
            return Some(if (l.v1090 != 0_i64) { 2467 } else { 2471 });
        }
        2467 => {
            return Some(if (l.v1090 == 1_i64) { 2468 } else { 2469 });
        }
        2468 => {
            l.v774 = ((l.v11.wrapping_add(16_i64)) as f64);
            return Some(2470);
        }
        2469 => {
            l.v774 = ((l.v11.wrapping_add(16_i64)) as f64);
            return Some(2470);
        }
        2470 => {
            return Some(2472);
        }
        2471 => {
            l.v1118 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v11.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v774 = (((_mm_unpackhi_pd(&[(l.v1118 as i64), (l.v1118 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v1118 as i64).wrapping_add(0_i64)))) as f64);
            return Some(2472);
        }
        2472 => {
            return Some(2483);
        }
        2473 => {
            return Some(2474);
        }
        2474 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v774 = (sub_a05bb0(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v11.wrapping_add(16_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v11.wrapping_add(24_i64))]); 0_i64 }), 0_i64]) as f64);
            return Some(if ((0_i64.wrapping_add(0_i64)) == 5_i64) { 2475 } else { 2477 });
        }
        2475 => {
            return Some(2483);
        }
        2476 => {
            return Some(2477);
        }
        2477 => {
            l.v775 = (0_i64 as f64);
            l.v773 = (((l.v1275 as i64).wrapping_add(0_i64)) as u64);
            return Some(2481);
        }
        2478 => {
            return Some(2479);
        }
        2479 => {
            return Some(2456);
        }
        _ => None,
    }
}

// split-helper 63/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=2480..2520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part62(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2480 => {
            return Some(2481);
        }
        2481 => {
            return Some(2542);
        }
        2482 => {
            return Some(2483);
        }
        2483 => {
            l.v11 = (0_i64.wrapping_add(1_i64));
            l.v775 = (0_i64 as f64);
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 2484 } else { 2539 });
        }
        2484 => {
            let _ = (((l.v1270 as i64).wrapping_add(0_i64)), (0_i64.wrapping_add(2_i64)));
            l.v7 = 0_i64;
            l.v1263 = ((l.v774 as i64) as f64);
            return Some(2485);
        }
        2485 => {
            l.v1119 = (l.v11.wrapping_add(360_i64));
            l.v1281 = (l.v11.wrapping_add(626_i64));
            l.v6 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v1281))));
            l.v1120 = -1_i64;
            return Some(2486);
        }
        2486 => {
            return Some(if (l.v6 == 0_i64) { 2487 } else { 2493 });
        }
        2487 => {
            l.v1120 = l.v1281;
            return Some(2488);
        }
        2488 => {
            l.v775 = (0_i64 as f64);
            return Some(if (((l.v1270 as i64).wrapping_add(0_i64)) == 0_i64) { 2489 } else { 2491 });
        }
        2489 => {
            return Some(2540);
        }
        2490 => {
            return Some(2491);
        }
        2491 => {
            let _ = ((((l.v1270 as i64).wrapping_add(0_i64)).wrapping_neg()).wrapping_neg());
            l.v11 = (l.v11.wrapping_add(((8_i64.wrapping_mul(l.v1120)).wrapping_add(632_i64))));
            return Some(2485);
        }
        2492 => {
            return Some(2493);
        }
        2493 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v8 = (l.v1119.wrapping_add(24_i64));
            l.v1121 = ((l.v1119.wrapping_add(16_i64)) as u64);
            l.v1122 = (((l.v1121 as i64).wrapping_sub(2_i64)) as u64);
            return Some(if ((l.v1121 as i64) >= 2_i64) { 2494 } else { 2495 });
        }
        2494 => {
            l.v1121 = (2_i64 as u64);
            return Some(2495);
        }
        2495 => {
            l.v9 = ((l.v1122 as i64).wrapping_neg());
            l.v1123 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v1119.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            l.v774 = ((l.v1263 as i64) as f64);
            return Some(if ((l.v1123 as i64) != 0_i64) { 2496 } else { 2497 });
        }
        2496 => {
            l.v9 = (l.v1123 as i64);
            return Some(2497);
        }
        2497 => {
            l.v1124 = (((if (l.v9 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v9 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v1120 = (l.v1120 as i64).wrapping_add(1_i64) as i64;
            l.v6 = (l.v6 as i64).wrapping_sub(24_i64);
            l.v1119 = l.v8;
            return Some(if ((l.v1124 as i64) == 1_i64) { 2486 } else { 2498 });
        }
        2498 => {
            return Some(if ((l.v1124 as i64) != 0_i64) { 2499 } else { 2501 });
        }
        2499 => {
            return Some(2488);
        }
        2500 => {
            return Some(2501);
        }
        2501 => {
            l.v11 = (l.v11 as i64).wrapping_add((32_i64.wrapping_mul(l.v1120)));
            l.v1125 = (l.v11 as i32);
            return Some(if ((l.v1125 as i64) == 4_i64) { 2502 } else { 2518 });
        }
        2502 => {
            return Some(2503);
        }
        2503 => {
            return Some(if true { 2504 } else { 2511 });
        }
        2504 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v1126 = (l.v11.wrapping_add(24_i64));
            return Some(if (l.v1126 != 1_i64) { 2505 } else { 2507 });
        }
        2505 => {
            return Some(2511);
        }
        2506 => {
            return Some(2507);
        }
        2507 => {
            l.v11 = (l.v11.wrapping_add(16_i64));
            l.v1125 = (l.v11 as i32);
            return Some(if ((l.v1125 as i64) != 4_i64) { 2508 } else { 2510 });
        }
        2508 => {
            return Some(2519);
        }
        2509 => {
            return Some(2510);
        }
        2510 => {
            return Some(2503);
        }
        2511 => {
            return Some(if (l.v1126 != 0_i64) { 2512 } else { 2514 });
        }
        2512 => {
            return Some(2513);
        }
        2513 => {
            l.v773 = (((l.v1275 as i64).wrapping_add(0_i64)) as u64);
            l.v774 = ((l.v1263 as i64) as f64);
            l.v775 = (0_i64 as f64);
            return Some(2517);
        }
        2514 => {
            return Some(2515);
        }
        2515 => {
            l.v775 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(2516);
        }
        2516 => {
            l.v773 = (((l.v1275 as i64).wrapping_add(0_i64)) as u64);
            l.v774 = ((l.v1263 as i64) as f64);
            return Some(2517);
        }
        2517 => {
            return Some(2538);
        }
        2518 => {
            return Some(2519);
        }
        2519 => {
            return Some(match (l.v1125 as i64) {
                0_i64 => 2521, /* unrecovered variant at 0x863ca0 */
                1_i64 => 2523, /* unrecovered variant at 0x863ca0 */
                2_i64 => 2525, /* unrecovered variant at 0x863ca0 */
                3_i64 => 2533, /* unrecovered variant at 0x863ca0 */
                5_i64 => 2535, /* unrecovered variant at 0x863ca0 */
                _ => 2537, /* unrecovered default arm at 0x863ca0 */
            });
        }
        _ => None,
    }
}

// split-helper 64/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=2520..2560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part63(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2520 => {
            return Some(2521);
        }
        2521 => {
            return Some(2515);
        }
        2522 => {
            return Some(2523);
        }
        2523 => {
            l.v775 = ((l.v11.wrapping_add(1_i64)) as f64);
            return Some(2516);
        }
        2524 => {
            return Some(2525);
        }
        2525 => {
            l.v1127 = (l.v11.wrapping_add(8_i64));
            return Some(if (l.v1127 == 0_i64) { 2526 } else { 2528 });
        }
        2526 => {
            l.v1128 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v11.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v775 = (((_mm_unpackhi_pd(&[(l.v1128 as i64), (l.v1128 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v1128 as i64).wrapping_add(0_i64)))) as f64);
            return Some(2516);
        }
        2527 => {
            return Some(2528);
        }
        2528 => {
            l.v773 = (((l.v1275 as i64).wrapping_add(0_i64)) as u64);
            l.v774 = ((l.v1263 as i64) as f64);
            return Some(if (l.v1127 == 1_i64) { 2529 } else { 2530 });
        }
        2529 => {
            l.v775 = ((l.v11.wrapping_add(16_i64)) as f64);
            return Some(2531);
        }
        2530 => {
            l.v775 = ((l.v11.wrapping_add(16_i64)) as f64);
            return Some(2531);
        }
        2531 => {
            return Some(2537);
        }
        2532 => {
            return Some(2533);
        }
        2533 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v775 = (sub_a05bb0(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v11.wrapping_add(16_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v11.wrapping_add(24_i64))]); 0_i64 }), 0_i64]) as f64);
            return Some(2516);
        }
        2534 => {
            return Some(2535);
        }
        2535 => {
            return Some(2513);
        }
        2536 => {
            return Some(2537);
        }
        2537 => {
            return Some(2538);
        }
        2538 => {
            return Some(2541);
        }
        2539 => {
            return Some(2540);
        }
        2540 => {
            l.v773 = (((l.v1275 as i64).wrapping_add(0_i64)) as u64);
            return Some(2541);
        }
        2541 => {
            return Some(2542);
        }
        2542 => {
            return Some(2543);
        }
        2543 => {
            return Some(if ((sub_1fa22b0(&[({ let _d = (l.v775 as i64); if _d == 0 { 0_i64 } else { 0_i64.wrapping_div(_d) } })]).wrapping_add(((1.0_f64).to_bits() as i64))) <= (l.v1222 as i64)) { 2544 } else { 3265 });
        }
        2544 => {
            return Some(2545);
        }
        2545 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 2_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 2_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 2_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            l.v1270 = (0_i64 as i128);
            return Some(if ((((l.src.wrapping_add(0_i64)) as u8) as i64) == 5_i64) { 2546 } else { 2723 });
        }
        2546 => {
            l.v781 = (l.src.wrapping_add(1_i64));
            return Some(if ((l.src.wrapping_add(1_i64)) != 0_i64) { 2547 } else { 2722 });
        }
        2547 => {
            l.v1223 = ((l.n.wrapping_add(0_i64)) as u64);
            l.v7 = 0_i64;
            l.v9 = 0_i64;
            return Some(2548);
        }
        2548 => {
            l.v782 = (l.v781.wrapping_add(360_i64));
            l.v1250 = l.v781;
            l.v1281 = (l.v781.wrapping_add(313_i64));
            l.v11 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v1281))));
            l.v783 = -1_i64;
            return Some(2549);
        }
        2549 => {
            return Some(if (l.v11 == 0_i64) { 2550 } else { 2556 });
        }
        2550 => {
            l.v783 = l.v1281;
            return Some(2551);
        }
        2551 => {
            return Some(if ((l.v1223 as i64) == 0_i64) { 2552 } else { 2554 });
        }
        2552 => {
            return Some(2724);
        }
        2553 => {
            return Some(2554);
        }
        2554 => {
            l.v1223 = (l.v1223 as i64).wrapping_sub(1_i64) as u64;
            l.v781 = (l.v1250.wrapping_add(((8_i64.wrapping_mul(l.v783)).wrapping_add(632_i64))));
            return Some(2548);
        }
        2555 => {
            return Some(2556);
        }
        2556 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v6 = (l.v782.wrapping_add(24_i64));
            l.v784 = ((l.v782.wrapping_add(2_i64)) as u64);
            l.v785 = (((l.v784 as i64).wrapping_sub(2_i64)) as u64);
            return Some(if ((l.v784 as i64) >= 2_i64) { 2557 } else { 2558 });
        }
        2557 => {
            l.v784 = (2_i64 as u64);
            return Some(2558);
        }
        2558 => {
            l.v8 = ((l.v785 as i64).wrapping_neg());
            l.v786 = (memcmp(&[0_i64, ({ let _ = (0_i64, [(l.v782.wrapping_add(1_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v786 as i64) != 0_i64) { 2559 } else { 2560 });
        }
        2559 => {
            l.v8 = (l.v786 as i64);
            return Some(2560);
        }
        _ => None,
    }
}

// split-helper 65/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=2560..2600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part64(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2560 => {
            l.v787 = (((if (l.v8 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v8 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v783 = (l.v783 as i64).wrapping_add(1_i64) as i64;
            l.v11 = (l.v11 as i64).wrapping_sub(24_i64);
            l.v782 = l.v6;
            return Some(if ((l.v787 as i64) == 1_i64) { 2549 } else { 2561 });
        }
        2561 => {
            return Some(if ((l.v787 as i64) != 0_i64) { 2562 } else { 2564 });
        }
        2562 => {
            return Some(2551);
        }
        2563 => {
            return Some(2564);
        }
        2564 => {
            l.v788 = (32_i64.wrapping_mul(l.v783));
            l.v11 = l.v1250;
            return Some(if (((if ((l.v1250.wrapping_add(l.v788)) == 4_i64) { 1_i64 } else { 0_i64 }) & ((l.v1296 as i64) & (if ((l.size.wrapping_add(0_i64)) != 0_i64) { 1_i64 } else { 0_i64 }))) == 1_i64) { 2565 } else { 2721 });
        }
        2565 => {
            l.v11 = (l.v1250.wrapping_add(l.v788));
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v789 = ((l.v1250.wrapping_add((l.v788.wrapping_add(24_i64)))) as u64);
            l.v790 = 0_i64;
            l.v791 = (0_i64 as u64);
            return Some(2566);
        }
        2566 => {
            return Some(if true { 2567 } else { 2582 });
        }
        2567 => {
            return Some(if ((l.v791 as i64) >= (l.v789 as i64)) { 2568 } else { 2570 });
        }
        2568 => {
            return Some(2724);
        }
        2569 => {
            return Some(2570);
        }
        2570 => {
            l.v793 = (l.v11.wrapping_add(16_i64));
            return Some(if ((l.v793.wrapping_add(l.v790)) == 2_i64) { 2571 } else { 2581 });
        }
        2571 => {
            l.v794 = (l.v793.wrapping_add((l.v790.wrapping_add(8_i64))));
            return Some(if (l.v794 == 2_i64) { 2572 } else { 2573 });
        }
        2572 => {
            l.v792 = ((l.v793.wrapping_add((l.v790.wrapping_add(16_i64)))) as f64);
            return Some(2577);
        }
        2573 => {
            return Some(if (l.v794 == 1_i64) { 2574 } else { 2575 });
        }
        2574 => {
            l.v792 = ((l.v793.wrapping_add((l.v790.wrapping_add(16_i64)))) as f64);
            return Some(2576);
        }
        2575 => {
            l.v795 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v793.wrapping_add((l.v790.wrapping_add(16_i64)))), 0_i64]), 0_i64]) as i128);
            l.v792 = (((_mm_unpackhi_pd(&[(l.v795 as i64), (l.v795 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v795 as i64).wrapping_add(0_i64)))) as f64);
            return Some(2576);
        }
        2576 => {
            return Some(2577);
        }
        2577 => {
            return Some(if ((l.v792 as i64) == (l.v1314 as i64)) { 2578 } else { 2580 });
        }
        2578 => {
            return Some(2582);
        }
        2579 => {
            return Some(2580);
        }
        2580 => {
            return Some(2581);
        }
        2581 => {
            l.v791 = ((l.v791 as i64).wrapping_add((l.size.wrapping_add(0_i64))) as u64);
            l.v790 = (l.v790 as i64).wrapping_add((32_i64.wrapping_mul((l.size.wrapping_add(0_i64)))));
            return Some(2566);
        }
        2582 => {
            l.v8 = 1_i64;
            l.v1270 = (0_i64 as i128);
            l.v6 = l.v11;
            return Some(2583);
        }
        2583 => {
            return Some(if true { 2584 } else { 2638 });
        }
        2584 => {
            return Some(2585);
        }
        2585 => {
            return Some(if (l.v8 == (l.size.wrapping_add(0_i64))) { 2586 } else { 2588 });
        }
        2586 => {
            return Some(2724);
        }
        2587 => {
            return Some(2588);
        }
        2588 => {
            l.v818 = (-1_i64 as i8);
            return Some(if (((l.v791 as i64).wrapping_add(l.v8)) >= (l.v11.wrapping_add(24_i64))) { 2589 } else { 2591 });
        }
        2589 => {
            return Some(2590);
        }
        2590 => {
            l.v821 = l.ptr;
            return Some(2622);
        }
        2591 => {
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            l.v819 = ((l.v11.wrapping_add(16_i64)).wrapping_add((32_i64.wrapping_mul(((l.v791 as i64).wrapping_add(l.v8))))));
            l.v820 = (l.v819 as i8);
            return Some(match l.v819 {
                0_i64 => 2593, /* unrecovered variant at 0x863ca0 */
                1_i64 => 2595, /* unrecovered variant at 0x863ca0 */
                2_i64 => 2600, /* unrecovered variant at 0x863ca0 */
                3_i64 => 2611, /* unrecovered variant at 0x863ca0 */
                _ => 2616, /* unrecovered default arm at 0x863ca0 */
            });
        }
        2592 => {
            return Some(2593);
        }
        2593 => {
            return Some(2590);
        }
        2594 => {
            return Some(2595);
        }
        2595 => {
            l.v821 = l.ptr;
            return Some(if ((l.v819.wrapping_add(1_i64)) != 1_i64) { 2596 } else { 2598 });
        }
        2596 => {
            return Some(2623);
        }
        2597 => {
            return Some(2598);
        }
        2598 => {
            let _ = ((l.s2.wrapping_add(1_i64)), (l.v819.wrapping_add(1_i64)));
            l.v818 = (1_i64 as i8);
            return Some(2621);
        }
        2599 => {
            return Some(2600);
        }
        _ => None,
    }
}

// split-helper 66/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=2600..2640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part65(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a53 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab653 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edd251 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edd2e8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2600 => {
            l.v822 = (l.v819.wrapping_add(8_i64));
            return Some(if (l.v822 != 0_i64) { 2601 } else { 2605 });
        }
        2601 => {
            return Some(if (l.v822 == 1_i64) { 2602 } else { 2603 });
        }
        2602 => {
            l.v823 = ((l.v819.wrapping_add(16_i64)) as f64);
            return Some(2604);
        }
        2603 => {
            l.v823 = ((l.v819.wrapping_add(16_i64)) as f64);
            return Some(2604);
        }
        2604 => {
            return Some(2606);
        }
        2605 => {
            l.v825 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v819.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v823 = (((_mm_unpackhi_pd(&[(l.v825 as i64), (l.v825 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v825 as i64).wrapping_add(0_i64)))) as f64);
            return Some(2606);
        }
        2606 => {
            l.v821 = l.ptr;
            return Some(if ((l.v823 as i64) == ((0.0_f64).to_bits() as i64)) { 2607 } else { 2609 });
        }
        2607 => {
            return Some(2623);
        }
        2608 => {
            return Some(2609);
        }
        2609 => {
            let _ = ((l.s2.wrapping_add(8_i64)), (l.v819.wrapping_add(8_i64)));
            l.v818 = (2_i64 as i8);
            return Some(2621);
        }
        2610 => {
            return Some(2611);
        }
        2611 => {
            l.v821 = l.ptr;
            return Some(if ((l.v819.wrapping_add(24_i64)) == 0_i64) { 2612 } else { 2614 });
        }
        2612 => {
            return Some(2623);
        }
        2613 => {
            return Some(2614);
        }
        2614 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = sub_30da80(&[(0_i64.wrapping_add(8_i64)), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v819.wrapping_add(16_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v819.wrapping_add(24_i64))]); 0_i64 })]);
            l.v818 = (3_i64 as i8);
            return Some(2621);
        }
        2615 => {
            return Some(2616);
        }
        2616 => {
            l.v824 = (l.v819.wrapping_add(8_i64));
            return Some(if ((l.v820 as i64) == 4_i64) { 2617 } else { 2618 });
        }
        2617 => {
            let _ = sub_edd251(&[(0_i64.wrapping_add(8_i64)), 0_i64]);
            l.v818 = (4_i64 as i8);
            return Some(2619);
        }
        2618 => {
            let _ = sub_edd2e8(&[(0_i64.wrapping_add(8_i64)), 0_i64]);
            l.v818 = (5_i64 as i8);
            return Some(2619);
        }
        2619 => {
            return Some(2621);
        }
        2620 => {
            return Some(2621);
        }
        2621 => {
            l.v821 = l.s2;
            return Some(2622);
        }
        2622 => {
            return Some(2623);
        }
        2623 => {
            let _ = ((l.s2.wrapping_add(0_i64)), (l.v818 as i64));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 2_i64);
            let _ = ((l.ptr.wrapping_add(8_i64)), 0_i64);
            l.v826 = (l.v821 as i128);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v821.wrapping_add(1_i64)));
            let _ = (0_i64, (l.v826 as i64));
            l.v827 = (3_i64.wrapping_mul(0_i64));
            l.v7 = (l.v1269.wrapping_add((l.v827.wrapping_add(1_i64))));
            l.v828 = (l.v1269.wrapping_add((l.v827.wrapping_add(2_i64))));
            return Some(if (l.v828 != 6_i64) { 2624 } else { 2626 });
        }
        2624 => {
            return Some(2638);
        }
        2625 => {
            return Some(2626);
        }
        2626 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 2627 } else { 2629 });
        }
        2627 => {
            return Some(2711);
        }
        2628 => {
            return Some(2629);
        }
        2629 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) >= 3_i64) { 2630 } else { 2637 });
        }
        2630 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) == 3_i64) { 2631 } else { 2632 });
        }
        2631 => {
            let _ = sub_3f795d(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            return Some(2636);
        }
        2632 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) == 4_i64) { 2633 } else { 2634 });
        }
        2633 => {
            let _ = sub_cd6a53(&[(0_i64.wrapping_add(1_i64))]);
            return Some(2635);
        }
        2634 => {
            let _ = sub_eab653(&[(0_i64.wrapping_add(1_i64))]);
            return Some(2635);
        }
        2635 => {
            return Some(2636);
        }
        2636 => {
            return Some(2637);
        }
        2637 => {
            let _ = (0_i64, 0_i64);
            return Some(2583);
        }
        2638 => {
            return Some(if (l.v828 == 5_i64) { 2639 } else { 2710 });
        }
        2639 => {
            l.v9 = 0_i64;
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) != 0_i64) { 2640 } else { 2652 });
        }
        _ => None,
    }
}

// split-helper 67/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=2640..2680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part66(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a53 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab653 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edd251 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edd2e8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2640 => {
            return Some(if (bcmp(&[0_i64, 0_i64, 0_i64]) == 0_i64) { 2641 } else { 2651 });
        }
        2641 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) >= 3_i64) { 2642 } else { 2649 });
        }
        2642 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) == 3_i64) { 2643 } else { 2644 });
        }
        2643 => {
            let _ = sub_3f795d(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            return Some(2648);
        }
        2644 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) == 4_i64) { 2645 } else { 2646 });
        }
        2645 => {
            let _ = sub_cd6a53(&[(0_i64.wrapping_add(1_i64))]);
            return Some(2647);
        }
        2646 => {
            let _ = sub_eab653(&[(0_i64.wrapping_add(1_i64))]);
            return Some(2647);
        }
        2647 => {
            return Some(2648);
        }
        2648 => {
            return Some(2649);
        }
        2649 => {
            let _ = (0_i64, 0_i64);
            return Some(2585);
        }
        2650 => {
            return Some(2651);
        }
        2651 => {
            return Some(2709);
        }
        2652 => {
            l.v7 = (0_i64.wrapping_add(0_i64));
            return Some(match (0_i64.wrapping_add(0_i64)) {
                0_i64 => 2654, /* unrecovered variant at 0x863ca0 */
                1_i64 => 2656, /* unrecovered variant at 0x863ca0 */
                2_i64 => 2658, /* unrecovered variant at 0x863ca0 */
                3_i64 => 2660, /* unrecovered variant at 0x863ca0 */
                4_i64 => 2662, /* unrecovered variant at 0x863ca0 */
                5_i64 => 2664, /* unrecovered variant at 0x863ca0 */
                _ => 2666, /* unrecovered default arm at 0x863ca0 */
            });
        }
        2653 => {
            return Some(2654);
        }
        2654 => {
            return Some(2666);
        }
        2655 => {
            return Some(2656);
        }
        2656 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            return Some(2666);
        }
        2657 => {
            return Some(2658);
        }
        2658 => {
            let _ = ((l.ptr.wrapping_add(8_i64)), (0_i64.wrapping_add(1_i64)));
            return Some(2666);
        }
        2659 => {
            return Some(2660);
        }
        2660 => {
            let _ = sub_30da80(&[((0_i64.wrapping_add(0_i64)).wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(3_i64))]);
            return Some(2666);
        }
        2661 => {
            return Some(2662);
        }
        2662 => {
            let _ = sub_edd251(&[((0_i64.wrapping_add(0_i64)).wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64))]);
            return Some(2666);
        }
        2663 => {
            return Some(2664);
        }
        2664 => {
            let _ = sub_edd2e8(&[((0_i64.wrapping_add(0_i64)).wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64))]);
            return Some(2666);
        }
        2665 => {
            return Some(2666);
        }
        2666 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), l.v7);
            return Some(if ((0_i64.wrapping_add(0_i64)) >= 3_i64) { 2667 } else { 2674 });
        }
        2667 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) == 3_i64) { 2668 } else { 2669 });
        }
        2668 => {
            let _ = sub_3f795d(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            return Some(2673);
        }
        2669 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) == 4_i64) { 2670 } else { 2671 });
        }
        2670 => {
            let _ = sub_cd6a53(&[(0_i64.wrapping_add(1_i64))]);
            return Some(2672);
        }
        2671 => {
            let _ = sub_eab653(&[(0_i64.wrapping_add(1_i64))]);
            return Some(2672);
        }
        2672 => {
            return Some(2673);
        }
        2673 => {
            return Some(2674);
        }
        2674 => {
            let _ = (0_i64, (l.ptr.wrapping_add(0_i64)));
            l.v829 = 0_i64;
            return Some(if (l.v7 == 4_i64) { 2675 } else { 2688 });
        }
        2675 => {
            return Some(2676);
        }
        2676 => {
            return Some(if true { 2677 } else { 2684 });
        }
        2677 => {
            l.v830 = (l.v829.wrapping_add(3_i64));
            return Some(if (l.v830 != 1_i64) { 2678 } else { 2680 });
        }
        2678 => {
            return Some(2684);
        }
        2679 => {
            return Some(2680);
        }
        _ => None,
    }
}

// split-helper 68/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=2680..2720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part67(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a53 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab653 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2680 => {
            l.v829 = (l.v829.wrapping_add(2_i64));
            l.v7 = (l.v829.wrapping_add(0_i64));
            return Some(if (l.v7 != 4_i64) { 2681 } else { 2683 });
        }
        2681 => {
            return Some(2689);
        }
        2682 => {
            return Some(2683);
        }
        2683 => {
            return Some(2676);
        }
        2684 => {
            l.v1270 = (0_i64 as i128);
            return Some(if (l.v830 != 0_i64) { 2685 } else { 2687 });
        }
        2685 => {
            return Some(2686);
        }
        2686 => {
            l.v1270 = (0_i64 as i128);
            return Some(2687);
        }
        2687 => {
            return Some(2708);
        }
        2688 => {
            return Some(2689);
        }
        2689 => {
            l.v1270 = (0_i64 as i128);
            return Some(match l.v7 {
                0_i64 => 2691, /* unrecovered variant at 0x863ca0 */
                1_i64 => 2693, /* unrecovered variant at 0x863ca0 */
                2_i64 => 2695, /* unrecovered variant at 0x863ca0 */
                3_i64 => 2703, /* unrecovered variant at 0x863ca0 */
                5_i64 => 2705, /* unrecovered variant at 0x863ca0 */
                _ => 2707, /* unrecovered default arm at 0x863ca0 */
            });
        }
        2690 => {
            return Some(2691);
        }
        2691 => {
            return Some(2707);
        }
        2692 => {
            return Some(2693);
        }
        2693 => {
            l.v831 = (0_i64 as i128);
            let _ = ((l.v831 as i64), (l.v829.wrapping_add(1_i64)));
            l.v1270 = ((l.v831 as i64) as i128);
            return Some(2707);
        }
        2694 => {
            return Some(2695);
        }
        2695 => {
            l.v833 = (l.v829.wrapping_add(1_i64));
            return Some(if (l.v833 != 0_i64) { 2696 } else { 2700 });
        }
        2696 => {
            return Some(if (l.v833 == 1_i64) { 2697 } else { 2698 });
        }
        2697 => {
            l.v834 = (0_i64 as i128);
            let _ = ((l.v834 as i64), (l.v829.wrapping_add(2_i64)));
            l.v1270 = ((l.v834 as i64) as i128);
            return Some(2699);
        }
        2698 => {
            l.v1270 = ((l.v829.wrapping_add(2_i64)) as i128);
            return Some(2699);
        }
        2699 => {
            return Some(2701);
        }
        2700 => {
            l.v835 = (_mm_sub_pd(&[(0_i64.wrapping_add(2_i64)), 0_i64]) as i128);
            l.v836 = (_mm_unpackhi_pd(&[(l.v835 as i64), (l.v835 as i64)]) as i128);
            let _ = (((l.v836 as i64).wrapping_add(0_i64)), (((l.v836 as i64).wrapping_add(0_i64)).wrapping_add(((l.v835 as i64).wrapping_add(0_i64)))));
            l.v1270 = ((l.v836 as i64) as i128);
            return Some(2701);
        }
        2701 => {
            return Some(2707);
        }
        2702 => {
            return Some(2703);
        }
        2703 => {
            let _ = ((l.v832 as i64), sub_a05bb0(&[({ let _ = (0_i64.wrapping_add(2_i64)); ({ let _ = (0_i64.wrapping_add(3_i64)); 0_i64 }) })]));
            l.v1270 = ((l.v832 as i64) as i128);
            return Some(2707);
        }
        2704 => {
            return Some(2705);
        }
        2705 => {
            return Some(2686);
        }
        2706 => {
            return Some(2707);
        }
        2707 => {
            return Some(2708);
        }
        2708 => {
            return Some(2709);
        }
        2709 => {
            return Some(2710);
        }
        2710 => {
            return Some(2711);
        }
        2711 => {
            l.v11 = l.v6;
            return Some(if ((0_i64.wrapping_add(0_i64)) >= 3_i64) { 2712 } else { 2719 });
        }
        2712 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) == 3_i64) { 2713 } else { 2714 });
        }
        2713 => {
            let _ = sub_3f795d(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            return Some(2718);
        }
        2714 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) == 4_i64) { 2715 } else { 2716 });
        }
        2715 => {
            let _ = sub_cd6a53(&[(0_i64.wrapping_add(1_i64))]);
            return Some(2717);
        }
        2716 => {
            let _ = sub_eab653(&[(0_i64.wrapping_add(1_i64))]);
            return Some(2717);
        }
        2717 => {
            return Some(2718);
        }
        2718 => {
            return Some(2719);
        }
        2719 => {
            return Some(2585);
        }
        _ => None,
    }
}

// split-helper 69/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=2720..2760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part68(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaf5da = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2720 => {
            return Some(2721);
        }
        2721 => {
            return Some(2722);
        }
        2722 => {
            return Some(2723);
        }
        2723 => {
            return Some(2724);
        }
        2724 => {
            let _ = ((l.v1271.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v1271.wrapping_add(2_i64)), 0_i64);
            l.v837 = malloc(&[0_i64]);
            return Some(if (l.v837 == 0_i64) { 2725 } else { 2727 });
        }
        2725 => {
            return Some(3025);
        }
        2726 => {
            return Some(2727);
        }
        2727 => {
            l.v7 = l.v837;
            let _ = qmemcpy(&[l.v837, ("end_reason".as_ptr() as i64), 10_i64]);
            l.v838 = malloc(&[0_i64]);
            return Some(if (l.v838 != 0_i64) { 2728 } else { 3259 });
        }
        2728 => {
            let _ = (l.v838, 7236833111628931431_i64);
            let _ = ((((l.v1278.wrapping_add(0_i64)) as u8) as i64), 3_i64);
            let _ = ((l.v1278.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v1278.wrapping_add(2_i64)), l.v838);
            let _ = ((l.v1278.wrapping_add(3_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 10_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v7);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 10_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v1271);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = sub_eaf5da(&[0_i64, 0_i64, 0_i64]);
            l.v839 = malloc(&[0_i64]);
            return Some(if (l.v839 == 0_i64) { 2729 } else { 2731 });
        }
        2729 => {
            return Some(3256);
        }
        2730 => {
            return Some(2731);
        }
        2731 => {
            l.v840 = l.v839;
            let _ = ((l.v839.wrapping_add(4_i64)), 101_i64);
            let _ = (l.v839, 1919902579_i64);
            l.v841 = (l.v1271.wrapping_add(0_i64));
            return Some(if ((l.v1271.wrapping_add(0_i64)) != 0_i64) { 2732 } else { 2755 });
        }
        2732 => {
            l.v1225 = (l.v1271.wrapping_add(1_i64));
            l.v9 = 0_i64;
            return Some(2733);
        }
        2733 => {
            return Some(if (2_i64 != 0_i64) { 2734 } else { 2754 });
        }
        2734 => {
            l.v842 = (l.v841.wrapping_add(360_i64));
            l.v1253 = l.v841;
            l.v1281 = (l.v841.wrapping_add(626_i64));
            l.v6 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v1281))));
            l.v8 = -1_i64;
            return Some(2735);
        }
        2735 => {
            return Some(if (l.v6 == 0_i64) { 2736 } else { 2738 });
        }
        2736 => {
            l.v8 = l.v1281;
            return Some(2749);
        }
        2737 => {
            return Some(2738);
        }
        2738 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v7 = (l.v842.wrapping_add(24_i64));
            l.v843 = ((l.v842.wrapping_add(16_i64)) as u64);
            l.v844 = (((l.v843 as i64).wrapping_sub(5_i64)) as u64);
            return Some(if ((l.v843 as i64) >= 5_i64) { 2739 } else { 2740 });
        }
        2739 => {
            l.v843 = (5_i64 as u64);
            return Some(2740);
        }
        2740 => {
            l.v11 = ((l.v844 as i64).wrapping_neg());
            l.v845 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v842.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v845 as i64) != 0_i64) { 2741 } else { 2742 });
        }
        2741 => {
            l.v11 = (l.v845 as i64);
            return Some(2742);
        }
        2742 => {
            l.v846 = (((if (l.v11 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v11 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v8 = (l.v8 as i64).wrapping_add(1_i64) as i64;
            l.v6 = (l.v6 as i64).wrapping_sub(24_i64);
            l.v842 = l.v7;
            return Some(if ((l.v846 as i64) == 1_i64) { 2735 } else { 2743 });
        }
        2743 => {
            return Some(if ((l.v846 as i64) == 0_i64) { 2744 } else { 2748 });
        }
        2744 => {
            l.v6 = l.v1253;
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v1253);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v1225);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v8);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), l.v1271);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            l.v8 = (l.v8 as i64).wrapping_mul(32_i64);
            l.v847 = ((l.v1253.wrapping_add(l.v8)) as i128);
            let _ = ((l.s2.wrapping_add(16_i64)), (l.v1253.wrapping_add((l.v8.wrapping_add(16_i64)))));
            let _ = (l.s2, (l.v847 as i64));
            let _ = ((l.v1253.wrapping_add(l.v8)), 0_i64);
            return Some(if ((l.s2.wrapping_add(0_i64)) != 255_i64) { 2745 } else { 2746 });
        }
        2745 => {
            let _ = sub_cd6a26(&[0_i64]);
            return Some(2746);
        }
        2746 => {
            return Some(2757);
        }
        2747 => {
            return Some(2748);
        }
        2748 => {
            return Some(2749);
        }
        2749 => {
            return Some(if (l.v1225 != 0_i64) { 2750 } else { 2752 });
        }
        2750 => {
            l.v1225 = (l.v1225 as i64).wrapping_sub(1_i64) as i64;
            l.v841 = (l.v1253.wrapping_add(((8_i64.wrapping_mul(l.v8)).wrapping_add(632_i64))));
            return Some(2733);
        }
        2751 => {
            return Some(2752);
        }
        2752 => {
            return Some(2754);
        }
        2753 => {
            return Some(2733);
        }
        2754 => {
            let _ = ((l.ptr.wrapping_add(2_i64)), l.v1253);
            let _ = (((l.ptr.wrapping_add(3_i64)).wrapping_add(0_i64)), l.v8);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 5_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v840);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 5_i64);
            l.v848 = 3_i64;
            l.v849 = l.v1271;
            return Some(2756);
        }
        2755 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 5_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v839);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 5_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v1271);
            l.v848 = 4_i64;
            l.v849 = 0_i64;
            return Some(2756);
        }
        2756 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(l.v848)), l.v849);
            let _ = sub_eaf5da(&[0_i64, 0_i64, 0_i64]);
            return Some(2757);
        }
        2757 => {
            l.v850 = malloc(&[0_i64]);
            return Some(if (l.v850 != 0_i64) { 2758 } else { 3258 });
        }
        2758 => {
            l.v856 = l.v850;
            let _ = (l.v850, 8104332448549334900_i64);
            l.v857 = ((_mm_load_si128(&[(l.v1270 as i64)]).wrapping_add(0_i64)) as u64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            return Some(if ((((l.v857 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) { 2759 } else { 2760 });
        }
        2759 => {
            l.v858 = (0_i64 as i8);
            return Some(2761);
        }
        _ => None,
    }
}

// split-helper 70/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=2760..2800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part69(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1776f90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaf5da = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2760 => {
            let _ = sub_1776f90(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v858 = (2_i64 as i8);
            return Some(2761);
        }
        2761 => {
            let _ = ((((l.v1278.wrapping_add(0_i64)) as u8) as i64), (l.v858 as i64));
            let _ = ((l.v1278.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v1278.wrapping_add(2_i64)), ((l.v1270 as i64).wrapping_add(0_i64)));
            l.v859 = (l.v1271.wrapping_add(0_i64));
            return Some(if ((l.v1271.wrapping_add(0_i64)) != 0_i64) { 2762 } else { 2785 });
        }
        2762 => {
            l.v1226 = (l.v1271.wrapping_add(1_i64));
            l.v9 = 0_i64;
            return Some(2763);
        }
        2763 => {
            return Some(if (2_i64 != 0_i64) { 2764 } else { 2784 });
        }
        2764 => {
            l.v860 = (l.v859.wrapping_add(360_i64));
            l.v1254 = l.v859;
            let _ = (((l.v1270 as i64).wrapping_add(0_i64)), (l.v859.wrapping_add(626_i64)));
            l.v6 = (3_i64.wrapping_mul((8_i64.wrapping_mul(((l.v1270 as i64).wrapping_add(0_i64))))));
            l.v7 = -1_i64;
            return Some(2765);
        }
        2765 => {
            return Some(if (l.v6 == 0_i64) { 2766 } else { 2768 });
        }
        2766 => {
            l.v7 = ((l.v1270 as i64).wrapping_add(0_i64));
            return Some(2779);
        }
        2767 => {
            return Some(2768);
        }
        2768 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v11 = (l.v860.wrapping_add(24_i64));
            l.v861 = ((l.v860.wrapping_add(16_i64)) as u64);
            l.v862 = (((l.v861 as i64).wrapping_sub(8_i64)) as u64);
            return Some(if ((l.v861 as i64) >= 8_i64) { 2769 } else { 2770 });
        }
        2769 => {
            l.v861 = (8_i64 as u64);
            return Some(2770);
        }
        2770 => {
            l.v8 = ((l.v862 as i64).wrapping_neg());
            l.v863 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v860.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v863 as i64) != 0_i64) { 2771 } else { 2772 });
        }
        2771 => {
            l.v8 = (l.v863 as i64);
            return Some(2772);
        }
        2772 => {
            l.v864 = (((if (l.v8 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v8 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v7 = (l.v7 as i64).wrapping_add(1_i64) as i64;
            l.v6 = (l.v6 as i64).wrapping_sub(24_i64);
            l.v860 = l.v11;
            return Some(if ((l.v864 as i64) == 1_i64) { 2765 } else { 2773 });
        }
        2773 => {
            return Some(if ((l.v864 as i64) == 0_i64) { 2774 } else { 2778 });
        }
        2774 => {
            l.v6 = l.v1254;
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v1254);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v1226);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v7);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), l.v1271);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            l.v7 = (l.v7 as i64).wrapping_mul(32_i64);
            l.v865 = ((l.v1254.wrapping_add(l.v7)) as i128);
            let _ = ((l.s2.wrapping_add(16_i64)), (l.v1254.wrapping_add((l.v7.wrapping_add(16_i64)))));
            let _ = (l.s2, (l.v865 as i64));
            let _ = qmemcpy(&[(l.v1254.wrapping_add(l.v7)), l.v1278, 32_i64]);
            return Some(if ((l.s2.wrapping_add(0_i64)) != 255_i64) { 2775 } else { 2776 });
        }
        2775 => {
            let _ = sub_cd6a26(&[0_i64]);
            return Some(2776);
        }
        2776 => {
            return Some(2787);
        }
        2777 => {
            return Some(2778);
        }
        2778 => {
            return Some(2779);
        }
        2779 => {
            return Some(if (l.v1226 != 0_i64) { 2780 } else { 2782 });
        }
        2780 => {
            l.v1226 = (l.v1226 as i64).wrapping_sub(1_i64) as i64;
            l.v859 = (l.v1254.wrapping_add(((8_i64.wrapping_mul(l.v7)).wrapping_add(632_i64))));
            return Some(2763);
        }
        2781 => {
            return Some(2782);
        }
        2782 => {
            return Some(2784);
        }
        2783 => {
            return Some(2763);
        }
        2784 => {
            let _ = ((l.ptr.wrapping_add(2_i64)), l.v1254);
            let _ = (((l.ptr.wrapping_add(3_i64)).wrapping_add(0_i64)), l.v7);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 8_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v856);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 8_i64);
            l.v867 = l.v1271;
            l.v866 = 3_i64;
            return Some(2786);
        }
        2785 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 8_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v856);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 8_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v1271);
            l.v866 = 4_i64;
            l.v867 = 0_i64;
            return Some(2786);
        }
        2786 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(l.v866)), l.v867);
            let _ = sub_eaf5da(&[0_i64, 0_i64, 0_i64]);
            return Some(2787);
        }
        2787 => {
            l.v868 = malloc(&[0_i64]);
            return Some(if (l.v868 == 0_i64) { 2788 } else { 2790 });
        }
        2788 => {
            return Some(3237);
        }
        2789 => {
            return Some(2790);
        }
        2790 => {
            l.v869 = l.v868;
            let _ = ((l.v868.wrapping_add(2_i64)), 29285_i64);
            let _ = (l.v868, 1852729719_i64);
            return Some(match (l.v1301 as i64) {
                0_i64 => 2792, /* unrecovered variant at 0x863ca0 */
                1_i64 => 2794, /* unrecovered variant at 0x863ca0 */
                2_i64 => 2796, /* unrecovered variant at 0x863ca0 */
                3_i64 => 2804, /* unrecovered variant at 0x863ca0 */
                _ => 2807, /* unrecovered default arm at 0x863ca0 */
            });
        }
        2791 => {
            return Some(2792);
        }
        2792 => {
            l.v870 = (0_i64 as i8);
            return Some(2809);
        }
        2793 => {
            return Some(2794);
        }
        2794 => {
            l.v870 = ((((((l.v1301 as i64) as u64) >> 8) as u8) as i64) as i8);
            return Some(2809);
        }
        2795 => {
            return Some(2796);
        }
        2796 => {
            return Some(if (((l.v1301 as i64).wrapping_add(1_i64)) != 0_i64) { 2797 } else { 2801 });
        }
        2797 => {
            return Some(if (DWORD2(&[(l.v1301 as i64)]) == 1_i64) { 2798 } else { 2799 });
        }
        2798 => {
            l.v871 = (l.v1302 as f64);
            return Some(2800);
        }
        2799 => {
            l.v871 = (l.v1302 as f64);
            return Some(2800);
        }
        _ => None,
    }
}

// split-helper 71/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=2800..2840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part70(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaf5da = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2800 => {
            return Some(2802);
        }
        2801 => {
            l.v873 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[l.v1302, 0_i64]), 0_i64]) as i128);
            l.v871 = (((_mm_unpackhi_pd(&[(l.v873 as i64), (l.v873 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v873 as i64).wrapping_add(0_i64)))) as f64);
            return Some(2802);
        }
        2802 => {
            l.v872 = ((if ((l.v871 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(2805);
        }
        2803 => {
            return Some(2804);
        }
        2804 => {
            l.v872 = ((if (l.v1303 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(2805);
        }
        2805 => {
            l.v870 = ((if (l.v872 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) as i8);
            return Some(2809);
        }
        2806 => {
            return Some(2807);
        }
        2807 => {
            l.v870 = (1_i64 as i8);
            return Some(2809);
        }
        2808 => {
            return Some(2809);
        }
        2809 => {
            let _ = ((((l.v1278.wrapping_add(0_i64)) as u8) as i64), 1_i64);
            let _ = ((((((l.v1278.wrapping_add(0_i64)) as u64) >> 8) as u8) as i64), (l.v870 as i64));
            l.v874 = (l.v1271.wrapping_add(0_i64));
            return Some(if ((l.v1271.wrapping_add(0_i64)) != 0_i64) { 2810 } else { 2833 });
        }
        2810 => {
            l.v1227 = (l.v1271.wrapping_add(1_i64));
            l.v9 = 0_i64;
            return Some(2811);
        }
        2811 => {
            return Some(if (2_i64 != 0_i64) { 2812 } else { 2832 });
        }
        2812 => {
            l.v875 = (l.v874.wrapping_add(360_i64));
            l.v1255 = l.v874;
            let _ = (((l.v1270 as i64).wrapping_add(0_i64)), (l.v874.wrapping_add(626_i64)));
            l.v6 = (3_i64.wrapping_mul((8_i64.wrapping_mul(((l.v1270 as i64).wrapping_add(0_i64))))));
            l.v7 = -1_i64;
            return Some(2813);
        }
        2813 => {
            return Some(if (l.v6 == 0_i64) { 2814 } else { 2816 });
        }
        2814 => {
            l.v7 = ((l.v1270 as i64).wrapping_add(0_i64));
            return Some(2827);
        }
        2815 => {
            return Some(2816);
        }
        2816 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v11 = (l.v875.wrapping_add(24_i64));
            l.v876 = ((l.v875.wrapping_add(16_i64)) as u64);
            l.v877 = (((l.v876 as i64).wrapping_sub(6_i64)) as u64);
            return Some(if ((l.v876 as i64) >= 6_i64) { 2817 } else { 2818 });
        }
        2817 => {
            l.v876 = (6_i64 as u64);
            return Some(2818);
        }
        2818 => {
            l.v8 = ((l.v877 as i64).wrapping_neg());
            l.v878 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v875.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v878 as i64) != 0_i64) { 2819 } else { 2820 });
        }
        2819 => {
            l.v8 = (l.v878 as i64);
            return Some(2820);
        }
        2820 => {
            l.v879 = (((if (l.v8 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v8 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v7 = (l.v7 as i64).wrapping_add(1_i64) as i64;
            l.v6 = (l.v6 as i64).wrapping_sub(24_i64);
            l.v875 = l.v11;
            return Some(if ((l.v879 as i64) == 1_i64) { 2813 } else { 2821 });
        }
        2821 => {
            return Some(if ((l.v879 as i64) == 0_i64) { 2822 } else { 2826 });
        }
        2822 => {
            l.v6 = l.v1255;
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v1255);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v1227);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v7);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), l.v1271);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            l.v7 = (l.v7 as i64).wrapping_mul(32_i64);
            l.v880 = ((l.v1255.wrapping_add(l.v7)) as i128);
            let _ = ((l.s2.wrapping_add(16_i64)), (l.v1255.wrapping_add((l.v7.wrapping_add(16_i64)))));
            let _ = (l.s2, (l.v880 as i64));
            let _ = qmemcpy(&[(l.v1255.wrapping_add(l.v7)), l.v1278, 32_i64]);
            return Some(if ((l.s2.wrapping_add(0_i64)) != 255_i64) { 2823 } else { 2824 });
        }
        2823 => {
            let _ = sub_cd6a26(&[0_i64]);
            return Some(2824);
        }
        2824 => {
            return Some(2835);
        }
        2825 => {
            return Some(2826);
        }
        2826 => {
            return Some(2827);
        }
        2827 => {
            return Some(if (l.v1227 != 0_i64) { 2828 } else { 2830 });
        }
        2828 => {
            l.v1227 = (l.v1227 as i64).wrapping_sub(1_i64) as i64;
            l.v874 = (l.v1255.wrapping_add(((8_i64.wrapping_mul(l.v7)).wrapping_add(632_i64))));
            return Some(2811);
        }
        2829 => {
            return Some(2830);
        }
        2830 => {
            return Some(2832);
        }
        2831 => {
            return Some(2811);
        }
        2832 => {
            let _ = ((l.ptr.wrapping_add(2_i64)), l.v1255);
            let _ = (((l.ptr.wrapping_add(3_i64)).wrapping_add(0_i64)), l.v7);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v869);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 6_i64);
            l.v882 = l.v1271;
            l.v881 = 3_i64;
            return Some(2834);
        }
        2833 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v869);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v1271);
            l.v881 = 4_i64;
            l.v882 = 0_i64;
            return Some(2834);
        }
        2834 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(l.v881)), l.v882);
            let _ = sub_eaf5da(&[0_i64, 0_i64, 0_i64]);
            return Some(2835);
        }
        2835 => {
            l.v883 = malloc(&[0_i64]);
            return Some(if (l.v883 != 0_i64) { 2836 } else { 3255 });
        }
        2836 => {
            l.v884 = l.v883;
            let _ = ((l.v883.wrapping_add(4_i64)), 115_i64);
            let _ = (l.v883, 1819044203_i64);
            l.v885 = (l.v1271.wrapping_add(0_i64));
            return Some(if ((l.v1271.wrapping_add(0_i64)) != 0_i64) { 2837 } else { 2860 });
        }
        2837 => {
            l.v1228 = (l.v1271.wrapping_add(1_i64));
            l.v9 = 0_i64;
            return Some(2838);
        }
        2838 => {
            return Some(if (2_i64 != 0_i64) { 2839 } else { 2859 });
        }
        2839 => {
            l.v886 = (l.v885.wrapping_add(360_i64));
            l.v1256 = l.v885;
            let _ = (((l.v1270 as i64).wrapping_add(0_i64)), (l.v885.wrapping_add(626_i64)));
            l.v6 = (3_i64.wrapping_mul((8_i64.wrapping_mul(((l.v1270 as i64).wrapping_add(0_i64))))));
            l.v7 = -1_i64;
            return Some(2840);
        }
        _ => None,
    }
}

// split-helper 72/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=2840..2880
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part71(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaf5da = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2840 => {
            return Some(if (l.v6 == 0_i64) { 2841 } else { 2843 });
        }
        2841 => {
            l.v7 = ((l.v1270 as i64).wrapping_add(0_i64));
            return Some(2854);
        }
        2842 => {
            return Some(2843);
        }
        2843 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v11 = (l.v886.wrapping_add(24_i64));
            l.v887 = ((l.v886.wrapping_add(16_i64)) as u64);
            l.v888 = (((l.v887 as i64).wrapping_sub(5_i64)) as u64);
            return Some(if ((l.v887 as i64) >= 5_i64) { 2844 } else { 2845 });
        }
        2844 => {
            l.v887 = (5_i64 as u64);
            return Some(2845);
        }
        2845 => {
            l.v8 = ((l.v888 as i64).wrapping_neg());
            l.v889 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v886.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v889 as i64) != 0_i64) { 2846 } else { 2847 });
        }
        2846 => {
            l.v8 = (l.v889 as i64);
            return Some(2847);
        }
        2847 => {
            l.v890 = (((if (l.v8 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v8 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v7 = (l.v7 as i64).wrapping_add(1_i64) as i64;
            l.v6 = (l.v6 as i64).wrapping_sub(24_i64);
            l.v886 = l.v11;
            return Some(if ((l.v890 as i64) == 1_i64) { 2840 } else { 2848 });
        }
        2848 => {
            return Some(if ((l.v890 as i64) == 0_i64) { 2849 } else { 2853 });
        }
        2849 => {
            l.v6 = l.v1256;
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v1256);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v1228);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v7);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), l.v1271);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            l.v7 = (l.v7 as i64).wrapping_mul(32_i64);
            l.v891 = ((l.v1256.wrapping_add(l.v7)) as i128);
            let _ = ((l.s2.wrapping_add(16_i64)), (l.v1256.wrapping_add((l.v7.wrapping_add(16_i64)))));
            let _ = (l.s2, (l.v891 as i64));
            let _ = ((l.v1256.wrapping_add(l.v7)), 0_i64);
            return Some(if ((l.s2.wrapping_add(0_i64)) != 255_i64) { 2850 } else { 2851 });
        }
        2850 => {
            let _ = sub_cd6a26(&[0_i64]);
            return Some(2851);
        }
        2851 => {
            return Some(2862);
        }
        2852 => {
            return Some(2853);
        }
        2853 => {
            return Some(2854);
        }
        2854 => {
            return Some(if (l.v1228 != 0_i64) { 2855 } else { 2857 });
        }
        2855 => {
            l.v1228 = (l.v1228 as i64).wrapping_sub(1_i64) as i64;
            l.v885 = (l.v1256.wrapping_add(((8_i64.wrapping_mul(l.v7)).wrapping_add(632_i64))));
            return Some(2838);
        }
        2856 => {
            return Some(2857);
        }
        2857 => {
            return Some(2859);
        }
        2858 => {
            return Some(2838);
        }
        2859 => {
            let _ = ((l.ptr.wrapping_add(2_i64)), l.v1256);
            let _ = (((l.ptr.wrapping_add(3_i64)).wrapping_add(0_i64)), l.v7);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 5_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v884);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 5_i64);
            l.v893 = l.v1271;
            l.v892 = 3_i64;
            return Some(2861);
        }
        2860 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 5_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v883);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 5_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v1271);
            l.v892 = 4_i64;
            l.v893 = 0_i64;
            return Some(2861);
        }
        2861 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(l.v892)), l.v893);
            let _ = sub_eaf5da(&[0_i64, 0_i64, 0_i64]);
            return Some(2862);
        }
        2862 => {
            l.v894 = malloc(&[0_i64]);
            return Some(if (l.v894 != 0_i64) { 2863 } else { 3236 });
        }
        2863 => {
            l.v895 = l.v894;
            let _ = ((l.v894.wrapping_add(2_i64)), 29544_i64);
            let _ = (l.v894, 1952540004_i64);
            l.v896 = (l.v1271.wrapping_add(0_i64));
            return Some(if ((l.v1271.wrapping_add(0_i64)) != 0_i64) { 2864 } else { 2887 });
        }
        2864 => {
            l.v1229 = (l.v1271.wrapping_add(1_i64));
            l.v9 = 0_i64;
            return Some(2865);
        }
        2865 => {
            return Some(if (2_i64 != 0_i64) { 2866 } else { 2886 });
        }
        2866 => {
            l.v897 = (l.v896.wrapping_add(360_i64));
            l.v1257 = l.v896;
            let _ = (((l.v1270 as i64).wrapping_add(0_i64)), (l.v896.wrapping_add(626_i64)));
            l.v6 = (3_i64.wrapping_mul((8_i64.wrapping_mul(((l.v1270 as i64).wrapping_add(0_i64))))));
            l.v7 = -1_i64;
            return Some(2867);
        }
        2867 => {
            return Some(if (l.v6 == 0_i64) { 2868 } else { 2870 });
        }
        2868 => {
            l.v7 = ((l.v1270 as i64).wrapping_add(0_i64));
            return Some(2881);
        }
        2869 => {
            return Some(2870);
        }
        2870 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v11 = (l.v897.wrapping_add(24_i64));
            l.v898 = ((l.v897.wrapping_add(16_i64)) as u64);
            l.v899 = (((l.v898 as i64).wrapping_sub(6_i64)) as u64);
            return Some(if ((l.v898 as i64) >= 6_i64) { 2871 } else { 2872 });
        }
        2871 => {
            l.v898 = (6_i64 as u64);
            return Some(2872);
        }
        2872 => {
            l.v8 = ((l.v899 as i64).wrapping_neg());
            l.v900 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v897.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v900 as i64) != 0_i64) { 2873 } else { 2874 });
        }
        2873 => {
            l.v8 = (l.v900 as i64);
            return Some(2874);
        }
        2874 => {
            l.v901 = (((if (l.v8 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v8 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v7 = (l.v7 as i64).wrapping_add(1_i64) as i64;
            l.v6 = (l.v6 as i64).wrapping_sub(24_i64);
            l.v897 = l.v11;
            return Some(if ((l.v901 as i64) == 1_i64) { 2867 } else { 2875 });
        }
        2875 => {
            return Some(if ((l.v901 as i64) == 0_i64) { 2876 } else { 2880 });
        }
        2876 => {
            l.v6 = l.v1257;
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v1257);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v1229);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v7);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), l.v1271);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            l.v7 = (l.v7 as i64).wrapping_mul(32_i64);
            l.v902 = ((l.v1257.wrapping_add(l.v7)) as i128);
            let _ = ((l.s2.wrapping_add(16_i64)), (l.v1257.wrapping_add((l.v7.wrapping_add(16_i64)))));
            let _ = (l.s2, (l.v902 as i64));
            let _ = ((l.v1257.wrapping_add(l.v7)), 0_i64);
            return Some(if ((l.s2.wrapping_add(0_i64)) != 255_i64) { 2877 } else { 2878 });
        }
        2877 => {
            let _ = sub_cd6a26(&[0_i64]);
            return Some(2878);
        }
        2878 => {
            return Some(2889);
        }
        2879 => {
            return Some(2880);
        }
        _ => None,
    }
}

// split-helper 73/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=2880..2920
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part72(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1776f90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9142 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaf5da = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2880 => {
            return Some(2881);
        }
        2881 => {
            return Some(if (l.v1229 != 0_i64) { 2882 } else { 2884 });
        }
        2882 => {
            l.v1229 = (l.v1229 as i64).wrapping_sub(1_i64) as i64;
            l.v896 = (l.v1257.wrapping_add(((8_i64.wrapping_mul(l.v7)).wrapping_add(632_i64))));
            return Some(2865);
        }
        2883 => {
            return Some(2884);
        }
        2884 => {
            return Some(2886);
        }
        2885 => {
            return Some(2865);
        }
        2886 => {
            let _ = ((l.ptr.wrapping_add(2_i64)), l.v1257);
            let _ = (((l.ptr.wrapping_add(3_i64)).wrapping_add(0_i64)), l.v7);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v895);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 6_i64);
            l.v904 = l.v1271;
            l.v903 = 3_i64;
            return Some(2888);
        }
        2887 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v894);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v1271);
            l.v903 = 4_i64;
            l.v904 = 0_i64;
            return Some(2888);
        }
        2888 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(l.v903)), l.v904);
            let _ = sub_eaf5da(&[0_i64, 0_i64, 0_i64]);
            return Some(2889);
        }
        2889 => {
            return Some(if (((l.v1290 as i64) != -1_i64) && (l.v1300 != 0_i64)) { 2890 } else { 2896 });
        }
        2890 => {
            let _ = ((l.v1278.wrapping_add(0_i64)), sub_ea9142(&[0_i64, 0_i64, 0_i64]));
            let _ = ((l.v1278.wrapping_add(1_i64)), l.v905);
            let _ = (l.v905, 1987208563_i64);
            let _ = ((l.v905.wrapping_add(2_i64)), 29285_i64);
            let _ = ((l.v1278.wrapping_add(2_i64)), 0_i64);
            l.v6 = (l.v1290 as i64);
            l.v7 = sub_ea9142(&[0_i64, 0_i64, 0_i64]);
            l.v907 = l.v906;
            return Some(if (l.v6 != 0_i64) { 2891 } else { 2892 });
        }
        2891 => {
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(2893);
        }
        2892 => {
            l.v6 = 0_i64;
            return Some(2893);
        }
        2893 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 3_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v7);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v907);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v6);
            let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.s2.wrapping_add(0_i64)) != 255_i64) { 2894 } else { 2895 });
        }
        2894 => {
            let _ = sub_cd6a26(&[0_i64]);
            return Some(2895);
        }
        2895 => {
            return Some(2896);
        }
        2896 => {
            l.v908 = malloc(&[0_i64]);
            return Some(if (l.v908 != 0_i64) { 2897 } else { 3235 });
        }
        2897 => {
            l.v914 = l.v908;
            let _ = ((l.v908.wrapping_add(2_i64)), 28271_i64);
            let _ = (l.v908, 1935762803_i64);
            return Some(if (0_i64 != 0_i64) { 2898 } else { 2899 });
        }
        2898 => {
            let _ = (l.s2, 0_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), l.s2);
            let _ = sub_225270(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(2899);
        }
        2899 => {
            l.v915 = 0_i64;
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            return Some(if (((0_i64.wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) { 2900 } else { 2901 });
        }
        2900 => {
            l.v916 = (0_i64 as i8);
            return Some(2902);
        }
        2901 => {
            l.v1258 = 0_i64;
            let _ = sub_1776f90(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v915 = l.v1258;
            l.v916 = (2_i64 as i8);
            return Some(2902);
        }
        2902 => {
            let _ = ((((l.v1278.wrapping_add(0_i64)) as u8) as i64), (l.v916 as i64));
            let _ = ((l.v1278.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v1278.wrapping_add(2_i64)), l.v915);
            l.v917 = (l.v1271.wrapping_add(0_i64));
            return Some(if ((l.v1271.wrapping_add(0_i64)) != 0_i64) { 2903 } else { 2926 });
        }
        2903 => {
            l.v1230 = (l.v1271.wrapping_add(1_i64));
            l.v9 = 0_i64;
            return Some(2904);
        }
        2904 => {
            return Some(if (2_i64 != 0_i64) { 2905 } else { 2925 });
        }
        2905 => {
            l.v918 = (l.v917.wrapping_add(360_i64));
            l.v1259 = l.v917;
            let _ = (((l.v1270 as i64).wrapping_add(0_i64)), (l.v917.wrapping_add(626_i64)));
            l.v6 = (3_i64.wrapping_mul((8_i64.wrapping_mul(((l.v1270 as i64).wrapping_add(0_i64))))));
            l.v7 = -1_i64;
            return Some(2906);
        }
        2906 => {
            return Some(if (l.v6 == 0_i64) { 2907 } else { 2909 });
        }
        2907 => {
            l.v7 = ((l.v1270 as i64).wrapping_add(0_i64));
            return Some(2920);
        }
        2908 => {
            return Some(2909);
        }
        2909 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v11 = (l.v918.wrapping_add(24_i64));
            l.v919 = ((l.v918.wrapping_add(16_i64)) as u64);
            l.v920 = (((l.v919 as i64).wrapping_sub(6_i64)) as u64);
            return Some(if ((l.v919 as i64) >= 6_i64) { 2910 } else { 2911 });
        }
        2910 => {
            l.v919 = (6_i64 as u64);
            return Some(2911);
        }
        2911 => {
            l.v8 = ((l.v920 as i64).wrapping_neg());
            l.v921 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v918.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v921 as i64) != 0_i64) { 2912 } else { 2913 });
        }
        2912 => {
            l.v8 = (l.v921 as i64);
            return Some(2913);
        }
        2913 => {
            l.v922 = (((if (l.v8 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v8 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v7 = (l.v7 as i64).wrapping_add(1_i64) as i64;
            l.v6 = (l.v6 as i64).wrapping_sub(24_i64);
            l.v918 = l.v11;
            return Some(if ((l.v922 as i64) == 1_i64) { 2906 } else { 2914 });
        }
        2914 => {
            return Some(if ((l.v922 as i64) == 0_i64) { 2915 } else { 2919 });
        }
        2915 => {
            l.v6 = l.v1259;
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v1259);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v1230);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v7);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), l.v1271);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            l.v7 = (l.v7 as i64).wrapping_mul(32_i64);
            l.v923 = ((l.v1259.wrapping_add(l.v7)) as i128);
            let _ = ((l.s2.wrapping_add(16_i64)), (l.v1259.wrapping_add((l.v7.wrapping_add(16_i64)))));
            let _ = (l.s2, (l.v923 as i64));
            let _ = qmemcpy(&[(l.v1259.wrapping_add(l.v7)), l.v1278, 32_i64]);
            l.v773 = (((l.v1275 as i64).wrapping_add(0_i64)) as u64);
            return Some(if ((l.s2.wrapping_add(0_i64)) != 255_i64) { 2916 } else { 2917 });
        }
        2916 => {
            let _ = sub_cd6a26(&[0_i64]);
            return Some(2917);
        }
        2917 => {
            return Some(2928);
        }
        2918 => {
            return Some(2919);
        }
        2919 => {
            return Some(2920);
        }
        _ => None,
    }
}

// split-helper 74/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=2920..2960
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part73(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1776f90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaf5da = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2920 => {
            return Some(if (l.v1230 != 0_i64) { 2921 } else { 2923 });
        }
        2921 => {
            l.v1230 = (l.v1230 as i64).wrapping_sub(1_i64) as i64;
            l.v917 = (l.v1259.wrapping_add(((8_i64.wrapping_mul(l.v7)).wrapping_add(632_i64))));
            return Some(2904);
        }
        2922 => {
            return Some(2923);
        }
        2923 => {
            return Some(2925);
        }
        2924 => {
            return Some(2904);
        }
        2925 => {
            let _ = ((l.ptr.wrapping_add(2_i64)), l.v1259);
            let _ = (((l.ptr.wrapping_add(3_i64)).wrapping_add(0_i64)), l.v7);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v914);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 6_i64);
            l.v925 = l.v1271;
            l.v924 = 3_i64;
            return Some(2927);
        }
        2926 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v914);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v1271);
            l.v924 = 4_i64;
            l.v925 = 0_i64;
            return Some(2927);
        }
        2927 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(l.v924)), l.v925);
            let _ = sub_eaf5da(&[0_i64, 0_i64, 0_i64]);
            l.v773 = (((l.v1275 as i64).wrapping_add(0_i64)) as u64);
            return Some(2928);
        }
        2928 => {
            l.v926 = malloc(&[0_i64]);
            return Some(if (l.v926 != 0_i64) { 2929 } else { 3024 });
        }
        2929 => {
            l.v932 = l.v926;
            let _ = qmemcpy(&[l.v926, ("bpp_gained".as_ptr() as i64), 10_i64]);
            let _ = (((l.v933 as i64).wrapping_add(1_i64)), (l.v1284.wrapping_add(1_i64)));
            let _ = ((l.v933 as i64), (l.v1284.wrapping_add(((l.v1313 as i64).wrapping_add(0_i64)))));
            let _ = (l.v1284, (l.v933 as i64));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            return Some(if ((((l.v933 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) { 2930 } else { 2931 });
        }
        2930 => {
            l.v934 = (0_i64 as i8);
            return Some(2932);
        }
        2931 => {
            let _ = sub_1776f90(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v934 = (2_i64 as i8);
            return Some(2932);
        }
        2932 => {
            let _ = ((((l.v1278.wrapping_add(0_i64)) as u8) as i64), (l.v934 as i64));
            let _ = ((l.v1278.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v1278.wrapping_add(2_i64)), (l.v1284.wrapping_add(0_i64)));
            l.v935 = (l.v1271.wrapping_add(0_i64));
            return Some(if ((l.v1271.wrapping_add(0_i64)) != 0_i64) { 2933 } else { 2956 });
        }
        2933 => {
            let _ = ((l.v1284.wrapping_add(0_i64)), (l.v1271.wrapping_add(1_i64)));
            return Some(2934);
        }
        2934 => {
            return Some(if (2_i64 != 0_i64) { 2935 } else { 2955 });
        }
        2935 => {
            l.v936 = (l.v935.wrapping_add(360_i64));
            l.v1260 = l.v935;
            l.v1231 = (l.v935.wrapping_add(626_i64));
            l.v6 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v1231))));
            l.v937 = -1_i64;
            return Some(2936);
        }
        2936 => {
            return Some(if (l.v6 == 0_i64) { 2937 } else { 2939 });
        }
        2937 => {
            l.v937 = l.v1231;
            return Some(2950);
        }
        2938 => {
            return Some(2939);
        }
        2939 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v938 = (l.v936.wrapping_add(24_i64));
            l.v939 = ((l.v936.wrapping_add(16_i64)) as u64);
            l.v940 = (((l.v939 as i64).wrapping_sub(10_i64)) as u64);
            return Some(if ((l.v939 as i64) >= 10_i64) { 2940 } else { 2941 });
        }
        2940 => {
            l.v939 = (10_i64 as u64);
            return Some(2941);
        }
        2941 => {
            l.v941 = ((l.v940 as i64).wrapping_neg());
            l.v942 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v936.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v942 as i64) != 0_i64) { 2942 } else { 2943 });
        }
        2942 => {
            l.v941 = (l.v942 as i64);
            return Some(2943);
        }
        2943 => {
            l.v943 = (((if (l.v941 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v941 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v937 = (l.v937 as i64).wrapping_add(1_i64) as i64;
            l.v6 = (l.v6 as i64).wrapping_sub(24_i64);
            l.v936 = l.v938;
            return Some(if ((l.v943 as i64) == 1_i64) { 2936 } else { 2944 });
        }
        2944 => {
            return Some(if ((l.v943 as i64) == 0_i64) { 2945 } else { 2949 });
        }
        2945 => {
            l.v6 = l.v1260;
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v1260);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), (l.v1284.wrapping_add(0_i64)));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v937);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), l.v1271);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            l.v944 = (32_i64.wrapping_mul(l.v937));
            l.v945 = ((l.v1260.wrapping_add(l.v944)) as i128);
            let _ = ((l.s2.wrapping_add(16_i64)), (l.v1260.wrapping_add((l.v944.wrapping_add(16_i64)))));
            let _ = (l.s2, (l.v945 as i64));
            let _ = qmemcpy(&[(l.v1260.wrapping_add(l.v944)), l.v1278, 32_i64]);
            l.v773 = (((l.v1275 as i64).wrapping_add(0_i64)) as u64);
            return Some(if ((l.s2.wrapping_add(0_i64)) != 255_i64) { 2946 } else { 2947 });
        }
        2946 => {
            let _ = sub_cd6a26(&[0_i64]);
            return Some(2947);
        }
        2947 => {
            return Some(2958);
        }
        2948 => {
            return Some(2949);
        }
        2949 => {
            return Some(2950);
        }
        2950 => {
            l.v773 = (((l.v1275 as i64).wrapping_add(0_i64)) as u64);
            return Some(if ((l.v1284.wrapping_add(0_i64)) != 0_i64) { 2951 } else { 2953 });
        }
        2951 => {
            let _ = (((l.v1284.wrapping_add(0_i64)).wrapping_neg()).wrapping_neg());
            l.v935 = (l.v1260.wrapping_add(((8_i64.wrapping_mul(l.v937)).wrapping_add(632_i64))));
            return Some(2934);
        }
        2952 => {
            return Some(2953);
        }
        2953 => {
            return Some(2955);
        }
        2954 => {
            return Some(2934);
        }
        2955 => {
            let _ = ((l.ptr.wrapping_add(2_i64)), l.v1260);
            let _ = (((l.ptr.wrapping_add(3_i64)).wrapping_add(0_i64)), l.v937);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 10_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v932);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 10_i64);
            l.v947 = l.v1271;
            l.v946 = 3_i64;
            return Some(2957);
        }
        2956 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 10_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v932);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 10_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v1271);
            l.v946 = 4_i64;
            l.v947 = 0_i64;
            return Some(2957);
        }
        2957 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(l.v946)), l.v947);
            let _ = sub_eaf5da(&[0_i64, 0_i64, 0_i64]);
            return Some(2958);
        }
        2958 => {
            l.v948 = malloc(&[0_i64]);
            return Some(if (l.v948 != 0_i64) { 2959 } else { 3021 });
        }
        2959 => {
            l.v954 = l.v948;
            let _ = qmemcpy(&[l.v948, ("bpp_gained_uncapped".as_ptr() as i64), 19_i64]);
            l.v955 = ((_mm_load_si128(&[(l.v1287 as i64)]).wrapping_add(0_i64)) as u64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            return Some(if ((((l.v955 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) { 2960 } else { 2961 });
        }
        _ => None,
    }
}

// split-helper 75/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=2960..3000
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part74(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1776f90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaf5da = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2960 => {
            l.v956 = (0_i64 as i8);
            return Some(2962);
        }
        2961 => {
            let _ = sub_1776f90(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v956 = (2_i64 as i8);
            return Some(2962);
        }
        2962 => {
            let _ = ((((l.v1278.wrapping_add(0_i64)) as u8) as i64), (l.v956 as i64));
            let _ = ((l.v1278.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v1278.wrapping_add(2_i64)), ((l.v1287 as i64).wrapping_add(0_i64)));
            l.v957 = (l.v1271.wrapping_add(0_i64));
            return Some(if ((l.v1271.wrapping_add(0_i64)) != 0_i64) { 2963 } else { 2986 });
        }
        2963 => {
            l.v1261 = (l.v1271.wrapping_add(1_i64));
            return Some(2964);
        }
        2964 => {
            return Some(if (2_i64 != 0_i64) { 2965 } else { 2985 });
        }
        2965 => {
            l.v958 = (l.v957.wrapping_add(180_i64));
            let _ = ((l.v1284.wrapping_add(0_i64)), l.v957);
            let _ = (((l.v1287 as i64).wrapping_add(0_i64)), (l.v957.wrapping_add(313_i64)));
            l.v6 = (3_i64.wrapping_mul((8_i64.wrapping_mul(((((l.v1287 as i64).wrapping_add(0_i64)) as u32) as i64)))));
            l.v959 = -1_i64;
            return Some(2966);
        }
        2966 => {
            return Some(if (l.v6 == 0_i64) { 2967 } else { 2969 });
        }
        2967 => {
            l.v959 = ((l.v1287 as i64).wrapping_add(0_i64));
            return Some(2980);
        }
        2968 => {
            return Some(2969);
        }
        2969 => {
            l.v960 = (l.v958.wrapping_add(12_i64));
            l.v961 = ((l.v958.wrapping_add(2_i64)) as u64);
            l.v962 = (((l.v961 as i64).wrapping_sub(19_i64)) as u64);
            return Some(if ((l.v961 as i64) >= 19_i64) { 2970 } else { 2971 });
        }
        2970 => {
            l.v961 = (19_i64 as u64);
            return Some(2971);
        }
        2971 => {
            l.v963 = ((l.v962 as i64).wrapping_neg());
            l.v964 = (memcmp(&[0_i64, ({ let _ = (0_i64, [(l.v958.wrapping_add(1_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v964 as i64) != 0_i64) { 2972 } else { 2973 });
        }
        2972 => {
            l.v963 = (l.v964 as i64);
            return Some(2973);
        }
        2973 => {
            l.v965 = (((if (l.v963 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v963 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v959 = (l.v959 as i64).wrapping_add(1_i64) as i64;
            l.v6 = (l.v6 as i64).wrapping_sub(24_i64);
            l.v958 = l.v960;
            return Some(if ((l.v965 as i64) == 1_i64) { 2966 } else { 2974 });
        }
        2974 => {
            return Some(if ((l.v965 as i64) == 0_i64) { 2975 } else { 2979 });
        }
        2975 => {
            l.v6 = (l.v1284.wrapping_add(0_i64));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), (l.v1284.wrapping_add(0_i64)));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v1261);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v959);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), l.v1271);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            l.v966 = (32_i64.wrapping_mul(l.v959));
            l.v967 = ((l.v6.wrapping_add(l.v966)) as i128);
            let _ = ((l.s2.wrapping_add(16_i64)), (l.v6.wrapping_add((l.v966.wrapping_add(16_i64)))));
            let _ = (l.s2, (l.v967 as i64));
            let _ = qmemcpy(&[(l.v6.wrapping_add(l.v966)), l.v1278, 32_i64]);
            l.v773 = (((l.v1275 as i64).wrapping_add(0_i64)) as u64);
            return Some(if ((l.s2.wrapping_add(0_i64)) != 255_i64) { 2976 } else { 2977 });
        }
        2976 => {
            let _ = sub_cd6a26(&[0_i64]);
            return Some(2977);
        }
        2977 => {
            return Some(2988);
        }
        2978 => {
            return Some(2979);
        }
        2979 => {
            return Some(2980);
        }
        2980 => {
            l.v773 = (((l.v1275 as i64).wrapping_add(0_i64)) as u64);
            return Some(if (l.v1261 != 0_i64) { 2981 } else { 2983 });
        }
        2981 => {
            l.v1261 = (l.v1261 as i64).wrapping_sub(1_i64) as i64;
            l.v957 = ((l.v1284.wrapping_add(0_i64)).wrapping_add((l.v959.wrapping_add(79_i64))));
            return Some(2964);
        }
        2982 => {
            return Some(2983);
        }
        2983 => {
            return Some(2985);
        }
        2984 => {
            return Some(2964);
        }
        2985 => {
            let _ = ((l.ptr.wrapping_add(2_i64)), (l.v1284.wrapping_add(0_i64)));
            let _ = (((l.ptr.wrapping_add(3_i64)).wrapping_add(0_i64)), l.v959);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 19_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v954);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 19_i64);
            l.v969 = l.v1271;
            l.v968 = 3_i64;
            return Some(2987);
        }
        2986 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 19_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v954);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 19_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v1271);
            l.v968 = 4_i64;
            l.v969 = 0_i64;
            return Some(2987);
        }
        2987 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(l.v968)), l.v969);
            let _ = sub_eaf5da(&[0_i64, 0_i64, 0_i64]);
            return Some(2988);
        }
        2988 => {
            l.v970 = malloc(&[0_i64]);
            return Some(if (l.v970 != 0_i64) { 2989 } else { 3020 });
        }
        2989 => {
            l.v976 = l.v970;
            let _ = qmemcpy(&[l.v970, ("bpp_remaining_cap".as_ptr() as i64), 17_i64]);
            l.v977 = ((_mm_load_si128(&[(l.v1297 as i64)]).wrapping_add(0_i64)) as u64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            return Some(if ((((l.v977 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) { 2990 } else { 2991 });
        }
        2990 => {
            l.v978 = (0_i64 as i8);
            return Some(2992);
        }
        2991 => {
            let _ = sub_1776f90(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v978 = (2_i64 as i8);
            return Some(2992);
        }
        2992 => {
            let _ = ((((l.v1278.wrapping_add(0_i64)) as u8) as i64), (l.v978 as i64));
            let _ = ((l.v1278.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v1278.wrapping_add(2_i64)), ((l.v1297 as i64).wrapping_add(0_i64)));
            l.v979 = (l.v1271.wrapping_add(0_i64));
            return Some(if ((l.v1271.wrapping_add(0_i64)) != 0_i64) { 2993 } else { 3016 });
        }
        2993 => {
            let _ = ((l.v1284.wrapping_add(0_i64)), (l.v1271.wrapping_add(1_i64)));
            return Some(2994);
        }
        2994 => {
            return Some(if (2_i64 != 0_i64) { 2995 } else { 3015 });
        }
        2995 => {
            l.v980 = (l.v979.wrapping_add(360_i64));
            l.v1262 = l.v979;
            let _ = (((l.v1287 as i64).wrapping_add(0_i64)), (l.v979.wrapping_add(626_i64)));
            l.v6 = (3_i64.wrapping_mul((8_i64.wrapping_mul(((((l.v1287 as i64).wrapping_add(0_i64)) as u32) as i64)))));
            l.v981 = -1_i64;
            return Some(2996);
        }
        2996 => {
            return Some(if (l.v6 == 0_i64) { 2997 } else { 2999 });
        }
        2997 => {
            l.v981 = ((l.v1287 as i64).wrapping_add(0_i64));
            return Some(3010);
        }
        2998 => {
            return Some(2999);
        }
        2999 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v982 = (l.v980.wrapping_add(24_i64));
            l.v983 = ((l.v980.wrapping_add(16_i64)) as u64);
            l.v984 = (((l.v983 as i64).wrapping_sub(17_i64)) as u64);
            return Some(if ((l.v983 as i64) >= 17_i64) { 3000 } else { 3001 });
        }
        _ => None,
    }
}

// split-helper 76/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=3000..3040
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part75(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13d0980 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62cab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_63e050 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_653b30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaf5da = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        3000 => {
            l.v983 = (17_i64 as u64);
            return Some(3001);
        }
        3001 => {
            l.v985 = ((l.v984 as i64).wrapping_neg());
            l.v986 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v980.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v986 as i64) != 0_i64) { 3002 } else { 3003 });
        }
        3002 => {
            l.v985 = (l.v986 as i64);
            return Some(3003);
        }
        3003 => {
            l.v987 = (((if (l.v985 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v985 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v981 = (l.v981 as i64).wrapping_add(1_i64) as i64;
            l.v6 = (l.v6 as i64).wrapping_sub(24_i64);
            l.v980 = l.v982;
            return Some(if ((l.v987 as i64) == 1_i64) { 2996 } else { 3004 });
        }
        3004 => {
            return Some(if ((l.v987 as i64) == 0_i64) { 3005 } else { 3009 });
        }
        3005 => {
            l.v6 = l.v1262;
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v1262);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), (l.v1284.wrapping_add(0_i64)));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v981);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), l.v1271);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            l.v988 = (32_i64.wrapping_mul(l.v981));
            l.v989 = ((l.v1262.wrapping_add(l.v988)) as i128);
            let _ = ((l.s2.wrapping_add(16_i64)), (l.v1262.wrapping_add((l.v988.wrapping_add(16_i64)))));
            let _ = (l.s2, (l.v989 as i64));
            let _ = qmemcpy(&[(l.v1262.wrapping_add(l.v988)), l.v1278, 32_i64]);
            l.v773 = (((l.v1275 as i64).wrapping_add(0_i64)) as u64);
            return Some(if ((l.s2.wrapping_add(0_i64)) != 255_i64) { 3006 } else { 3007 });
        }
        3006 => {
            let _ = sub_cd6a26(&[0_i64]);
            return Some(3007);
        }
        3007 => {
            return Some(3018);
        }
        3008 => {
            return Some(3009);
        }
        3009 => {
            return Some(3010);
        }
        3010 => {
            l.v773 = (((l.v1275 as i64).wrapping_add(0_i64)) as u64);
            return Some(if ((l.v1284.wrapping_add(0_i64)) != 0_i64) { 3011 } else { 3013 });
        }
        3011 => {
            let _ = (((l.v1284.wrapping_add(0_i64)).wrapping_neg()).wrapping_neg());
            l.v979 = (l.v1262.wrapping_add(((8_i64.wrapping_mul(l.v981)).wrapping_add(632_i64))));
            return Some(2994);
        }
        3012 => {
            return Some(3013);
        }
        3013 => {
            return Some(3015);
        }
        3014 => {
            return Some(2994);
        }
        3015 => {
            let _ = ((l.ptr.wrapping_add(2_i64)), l.v1262);
            let _ = (((l.ptr.wrapping_add(3_i64)).wrapping_add(0_i64)), l.v981);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 17_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v976);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 17_i64);
            l.v991 = l.v1271;
            l.v990 = 3_i64;
            return Some(3017);
        }
        3016 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 17_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v976);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 17_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v1271);
            l.v990 = 4_i64;
            l.v991 = 0_i64;
            return Some(3017);
        }
        3017 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(l.v990)), l.v991);
            let _ = sub_eaf5da(&[0_i64, 0_i64, 0_i64]);
            return Some(3018);
        }
        3018 => {
            let _ = qmemcpy(&[(l.s2.wrapping_add(7_i64)), l.v1271, 24_i64]);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 5_i64);
            let _ = qmemcpy(&[((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.s2, 31_i64]);
            let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) });
            let _ = sub_cd6a26(&[0_i64]);
            return Some(3266);
        }
        3019 => {
            return Some(3020);
        }
        3020 => {
            return Some(3022);
        }
        3021 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(3022);
        }
        3022 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(3023);
        }
        3023 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(3024);
        }
        3024 => {
            return Some(3025);
        }
        3025 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(3026);
        }
        3026 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(3027);
        }
        3027 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(3028);
        }
        3028 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(3029);
        }
        3029 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(3030);
        }
        3030 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(3031);
        }
        3031 => {
            return Some(if (((((l.v1278.wrapping_add(0_i64)) as u8) as i64) == 0_i64) || (sub_13d0980(&[0_i64, ((0_i64.wrapping_add(0_i64)).wrapping_add(69888_i64))]) != 0_i64)) { 3032 } else { 3035 });
        }
        3032 => {
            return Some(3033);
        }
        3033 => {
            let _ = sub_62cab0(&[0_i64]);
            return Some(3230);
        }
        3034 => {
            return Some(3035);
        }
        3035 => {
            return Some(3036);
        }
        3036 => {
            let _ = sub_62cab0(&[0_i64]);
            return Some(3037);
        }
        3037 => {
            let _ = sub_63e050(&[0_i64, 0_i64, (0_i64.wrapping_add(248_i64))]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 3038 } else { 3041 });
        }
        3038 => {
            return Some(3039);
        }
        3039 => {
            let _ = sub_653b30(&[0_i64]);
            return Some(3230);
        }
        _ => None,
    }
}

// split-helper 77/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=3040..3080
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part76(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13d0980 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62cab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62e830 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_653b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_653b30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_653e60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_665ac0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_873610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        3040 => {
            return Some(3041);
        }
        3041 => {
            l.v1283 = ((l.ptr.wrapping_add(2_i64)).wrapping_add(1_i64));
            let _ = (0_i64, ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)));
            return Some(if ((((l.ptr.wrapping_add(0_i64)).wrapping_add(8_i64)) == 0_i64) || (sub_13d0980(&[0_i64, ((0_i64.wrapping_add(0_i64)).wrapping_add(69888_i64))]) != 0_i64)) { 3042 } else { 3225 });
        }
        3042 => {
            let _ = sub_62cab0(&[0_i64]);
            return Some(3043);
        }
        3043 => {
            return Some(if true { 3044 } else { 3069 });
        }
        3044 => {
            let _ = sub_62cab0(&[0_i64]);
            let _ = sub_62cab0(&[0_i64]);
            let _ = sub_62cab0(&[0_i64]);
            let _ = sub_62cab0(&[0_i64]);
            l.v221 = (l.size as f64);
            l.v222 = (((l.v1276 as i64).wrapping_add(0_i64)) as f64);
            return Some(if ((l.v11.wrapping_add(8_i64)) != -1_i64) { 3045 } else { 3047 });
        }
        3045 => {
            return Some(841);
        }
        3046 => {
            return Some(3047);
        }
        3047 => {
            return Some(3048);
        }
        3048 => {
            l.v6 = ((l.v1275 as i64).wrapping_add(0_i64));
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            l.v9 = (l.v11.wrapping_add(32_i64));
            return Some(if (l.v9 < 0_i64) { 3049 } else { 3051 });
        }
        3049 => {
            return Some(3197);
        }
        3050 => {
            return Some(3051);
        }
        3051 => {
            l.v1232 = (0_i64.wrapping_add(((l.v1275 as i64).wrapping_add(0_i64))));
            return Some(if (l.v9 == 0_i64) { 3052 } else { 3054 });
        }
        3052 => {
            return Some(3069);
        }
        3053 => {
            return Some(3054);
        }
        3054 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v1145 = (l.v11.wrapping_add(24_i64));
            l.v1146 = sub_308640(&[0_i64, 0_i64]);
            return Some(if (l.v1146 != 0_i64) { 3055 } else { 3057 });
        }
        3055 => {
            l.v1269 = l.v1146;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v6 = ((l.v1275 as i64).wrapping_add(0_i64));
            l.v221 = (l.size as f64);
            l.v222 = (((l.v1276 as i64).wrapping_add(0_i64)) as f64);
            return Some(3070);
        }
        3056 => {
            return Some(3057);
        }
        3057 => {
            return Some(3058);
        }
        3058 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(3059);
        }
        3059 => {
            let _ = qmemcpy(&[l.v1271, ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 24_i64]);
            let _ = sub_62e830(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 3060 } else { 3062 });
        }
        3060 => {
            let _ = sub_653e60(&[0_i64]);
            let _ = sub_653b00(&[0_i64]);
            return Some(3229);
        }
        3061 => {
            return Some(3062);
        }
        3062 => {
            l.v1196 = ((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64));
            l.v1302 = ((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64));
            l.v1301 = ((l.ptr.wrapping_add(8_i64)) as i128);
            let _ = qmemcpy(&[l.ptr, l.v1271, 24_i64]);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(3_i64)).wrapping_add(1_i64)), l.v1283);
            let _ = sub_665ac0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.s2.wrapping_add(0_i64)) != 255_i64) { 3063 } else { 3065 });
        }
        3063 => {
            let _ = sub_653b30(&[0_i64]);
            let _ = sub_653b00(&[0_i64]);
            return Some(3230);
        }
        3064 => {
            return Some(3065);
        }
        3065 => {
            let _ = qmemcpy(&[l.v1278, (l.s2.wrapping_add(8_i64)), 0_i64]);
            l.v1197 = (sub_873610(&[0_i64, 0_i64]) as i8);
            let _ = sub_62cab0(&[0_i64]);
            let _ = sub_653b00(&[0_i64]);
            return Some(if ((l.v1197 as i64) != 0_i64) { 3066 } else { 3068 });
        }
        3066 => {
            return Some(3230);
        }
        3067 => {
            return Some(3068);
        }
        3068 => {
            return Some(3043);
        }
        3069 => {
            l.v1269 = (0_i64.wrapping_add(1_i64));
            return Some(3070);
        }
        3070 => {
            l.v1147 = (0_i64.wrapping_add(l.v6));
            return Some(if (l.v1147 != -1_i64) { 3071 } else { 3072 });
        }
        3071 => {
            l.v222 = (((l.v222 as i64).wrapping_mul((l.v6.wrapping_add(84992_i64)))) as f64);
            return Some(3072);
        }
        3072 => {
            l.v1148 = ((((l.v221 as i64).wrapping_mul((l.v222 as i64))).wrapping_add(((l.v221 as i64).wrapping_mul((l.v222 as i64))))) as f64);
            l.v1149 = (l.v7 ^ l.v8);
            return Some(if (l.v1149 == 4_i64) { 3073 } else { 3074 });
        }
        3073 => {
            l.v1152 = ((l.v11.wrapping_add(96_i64)) as f64);
            return Some(3215);
        }
        3074 => {
            return Some(if (l.v1149 != 3_i64) { 3075 } else { 3214 });
        }
        3075 => {
            l.v12 = (((((l.v12 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            l.v1150 = (0_i64 != 0_i64);
            return Some(if (l.v1149 == 2_i64) { 3076 } else { 3081 });
        }
        3076 => {
            l.v1151 = ((l.v11.wrapping_add(104_i64)) as u64);
            return Some(if ((l.v11.wrapping_add(96_i64)) != 0_i64) { 3077 } else { 3078 });
        }
        3077 => {
            l.v1152 = ((l.v1151 as i64) as f64);
            return Some(3079);
        }
        3078 => {
            l.v1153 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v1151 as i64), 0_i64]), 0_i64]) as i128);
            l.v1152 = (((_mm_unpackhi_pd(&[(l.v1153 as i64), (l.v1153 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v1153 as i64).wrapping_add(0_i64)))) as f64);
            return Some(3079);
        }
        3079 => {
            return Some(3216);
        }
        _ => None,
    }
}

// split-helper 78/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=3080..3120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part77(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9cacb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9cb0b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        3080 => {
            return Some(3081);
        }
        3081 => {
            return Some(3082);
        }
        3082 => {
            let _ = (((((l.v1276 as i64).wrapping_add(0_i64)) as u32) as i64), (l.v1150 as i64));
            l.v1157 = ((l.v1148 as i64) as f32);
            let _ = ((l.size.wrapping_add(0_i64)), (l.v1305.wrapping_add(1_i64)));
            l.v8 = (l.v1306 as i64);
            l.v1158 = (l.v11.wrapping_add(208_i64));
            l.v7 = ((l.v7 as i64) ^ l.v1158);
            l.v1159 = 5_i64;
            return Some(if (l.v7 < 10_i64) { 3083 } else { 3084 });
        }
        3083 => {
            l.v1159 = l.v7;
            return Some(3084);
        }
        3084 => {
            return Some(match l.v1159 {
                0_i64 => 3086, /* unrecovered variant at 0x863ca0 */
                1_i64 => 3088, /* unrecovered variant at 0x863ca0 */
                2_i64 => 3090, /* unrecovered variant at 0x863ca0 */
                3_i64 => 3095, /* unrecovered variant at 0x863ca0 */
                4_i64 => 3100, /* unrecovered variant at 0x863ca0 */
                5_i64 => 3108, /* unrecovered variant at 0x863ca0 */
                _ => 3110, /* unrecovered default arm at 0x863ca0 */
            });
        }
        3085 => {
            return Some(3086);
        }
        3086 => {
            l.v7 = (((((l.v7 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(3112);
        }
        3087 => {
            return Some(3088);
        }
        3088 => {
            l.v7 = (((((l.v7 as i64) >> 32) << 32) | (((l.v11.wrapping_add(216_i64)) as u32) as i64)));
            return Some(3112);
        }
        3089 => {
            return Some(3090);
        }
        3090 => {
            l.v1160 = ((l.v1148 as i64) as f32);
            l.v1161 = ((l.v11.wrapping_add(224_i64)) as u64);
            return Some(if ((l.v11.wrapping_add(216_i64)) != 0_i64) { 3091 } else { 3092 });
        }
        3091 => {
            l.v1163 = ((l.v1161 as i64) as f64);
            return Some(3093);
        }
        3092 => {
            l.v1162 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v1161 as i64), 0_i64]), 0_i64]) as i128);
            l.v1163 = (((_mm_unpackhi_pd(&[(l.v1162 as i64), (l.v1162 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v1162 as i64).wrapping_add(0_i64)))) as f64);
            return Some(3093);
        }
        3093 => {
            l.v7 = (((((l.v7 as i64) >> 8) << 8) | (((if ((l.v1163 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            return Some(3106);
        }
        3094 => {
            return Some(3095);
        }
        3095 => {
            l.v1160 = ((l.v1148 as i64) as f32);
            return Some(if ((l.v11.wrapping_add(216_i64)) != ((0.0_f64).to_bits() as i64)) { 3096 } else { 3098 });
        }
        3096 => {
            return Some(3104);
        }
        3097 => {
            return Some(3098);
        }
        3098 => {
            return Some(3102);
        }
        3099 => {
            return Some(3100);
        }
        3100 => {
            l.v1160 = ((l.v1148 as i64) as f32);
            return Some(if ((l.v11.wrapping_add(216_i64)) == ((0.0_f64).to_bits() as i64)) { 3101 } else { 3103 });
        }
        3101 => {
            return Some(3102);
        }
        3102 => {
            l.v7 = (((((l.v7 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(3105);
        }
        3103 => {
            return Some(3104);
        }
        3104 => {
            l.v7 = (((((l.v7 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(3105);
        }
        3105 => {
            return Some(3106);
        }
        3106 => {
            l.v1157 = ((l.v1160 as i64) as f32);
            return Some(3112);
        }
        3107 => {
            return Some(3108);
        }
        3108 => {
            l.v7 = (((((l.v7 as i64) >> 8) << 8) | (((if ((l.v11.wrapping_add(((8_i64.wrapping_mul((if (l.v1158 == -1_i64) { 1_i64 } else { 0_i64 }))).wrapping_add(224_i64)))) != 0_i64) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            return Some(3112);
        }
        3109 => {
            return Some(3110);
        }
        3110 => {
            l.v7 = (((((l.v7 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(3112);
        }
        3111 => {
            return Some(3112);
        }
        3112 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.size.wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v1306 as i64));
            let _ = ((l.v1292 as i64), (l.v1157 as i64));
            return Some(if (l.v1147 == -1_i64) { 3113 } else { 3115 });
        }
        3113 => {
            return Some(3174);
        }
        3114 => {
            return Some(3115);
        }
        3115 => {
            let _ = (l.v1284, (l.v1157 as i64));
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v6.wrapping_add(83912_i64))]); 0_i64 });
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), (l.v6.wrapping_add(83912_i64)));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            l.v11 = l.s2;
            let _ = sub_9cb0b0(&[0_i64, 0_i64, 0_i64]);
            l.v1291 = l.s2;
            return Some(if (l.s2 == -1_i64) { 3116 } else { 3118 });
        }
        3116 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            l.v1288 = (((((l.v1288 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(3146);
        }
        3117 => {
            return Some(3118);
        }
        3118 => {
            let _ = qmemcpy(&[((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.s2, 24_i64]);
            l.v1290 = ((l.s2.wrapping_add(24_i64)) as u64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 1_i64);
            l.v1164 = (sub_9cacb0(&[0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), 0_i64, 0_i64]) as u32);
            let _ = ((0_i64.wrapping_add(0_i64)), 1_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v1290 as i64));
            return Some(if (l.v8 < 0_i64) { 3119 } else { 3121 });
        }
        3119 => {
            return Some(3197);
        }
        _ => None,
    }
}

// split-helper 79/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=3120..3160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part78(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_109d660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_186230 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        3120 => {
            return Some(3121);
        }
        3121 => {
            return Some(if (l.v8 != 0_i64) { 3122 } else { 3126 });
        }
        3122 => {
            l.v11 = (l.v1164 as i64);
            l.v1165 = sub_308640(&[0_i64, 0_i64]);
            return Some(if (l.v1165 == 0_i64) { 3123 } else { 3125 });
        }
        3123 => {
            return Some(3194);
        }
        3124 => {
            return Some(3125);
        }
        3125 => {
            l.v1232 = l.v1165;
            let _ = memcpy(&[0_i64, (0_i64.wrapping_add(0_i64)), 0_i64]);
            l.v1164 = (l.v11 as u32);
            return Some(3127);
        }
        3126 => {
            l.v1232 = 1_i64;
            return Some(3127);
        }
        3127 => {
            l.v1166 = (0_i64.wrapping_add(l.v6));
            l.v1167 = (l.v6.wrapping_add(83904_i64));
            let _ = (((((l.v1287 as i64).wrapping_add(0_i64)) as u32) as i64), (l.v1164 as i64));
            l.v11 = sub_109d660(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v6.wrapping_add(83880_i64)) == 0_i64) { 3128 } else { 3130 });
        }
        3128 => {
            return Some(3129);
        }
        3129 => {
            let _ = sub_186230(&[(0_i64.wrapping_add(83864_i64)), (0_i64.wrapping_add(l.v6)), 0_i64]);
            return Some(3130);
        }
        3130 => {
            l.v1170 = (l.v6.wrapping_add(83864_i64));
            l.v214 = (0_i64.wrapping_add(l.v6));
            l.v1171 = ((l.v11.wrapping_shr((57_i64 as u32))) as u64);
            l.v1172 = (_mm_cvtsi32_si128(&[(l.v11.wrapping_shr((57_i64 as u32)))]) as i128);
            l.v1173 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v1172 as i64), (l.v1172 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v1174 = 0_i64;
            l.v1175 = 0_i64;
            return Some(3131);
        }
        3131 => {
            return Some(if (2_i64 != 0_i64) { 3132 } else { 3213 });
        }
        3132 => {
            l.v1176 = (l.v214 & l.v11);
            l.v1177 = (_mm_loadu_si128(&[(l.v1170.wrapping_add(l.v1176))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v1177 as i64), (l.v1173 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 3133 } else { 3198 });
        }
        3133 => {
            return Some(3134);
        }
        3134 => {
            return Some(if true { 3135 } else { 3142 });
        }
        3135 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v1179 = (l.v1170.wrapping_add((-2_i64.wrapping_mul((l.v214 & (l.v1176.wrapping_add(0_i64)))))));
            let _ = (0_i64, ((((l.v1287 as i64).wrapping_add(0_i64)) as u32) as i64));
            return Some(if (((((l.v1287 as i64).wrapping_add(0_i64)) as u32) as i64) == ((l.v1179.wrapping_add(-2_i64)).wrapping_add(0_i64))) { 3136 } else { 3138 });
        }
        3136 => {
            return Some(3142);
        }
        3137 => {
            return Some(3138);
        }
        3138 => {
            l.v1180 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v1180 = ((((((l.v1180 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            let _ = (0_i64, (l.v1180 as i64));
            return Some(if ((l.v1180 as i64) == 0_i64) { 3139 } else { 3141 });
        }
        3139 => {
            return Some(3199);
        }
        3140 => {
            return Some(3141);
        }
        3141 => {
            return Some(3134);
        }
        3142 => {
            l.v1181 = ((l.v1179.wrapping_add(-2_i64)).wrapping_add(1_i64));
            l.v215 = ((l.v1179.wrapping_add(-1_i64)).wrapping_add(0_i64));
            let _ = (((l.v1179.wrapping_add(-2_i64)).wrapping_add(1_i64)), l.v8);
            let _ = (((l.v1179.wrapping_add(-1_i64)).wrapping_add(0_i64)), l.v1232);
            let _ = (((l.v1179.wrapping_add(-1_i64)).wrapping_add(1_i64)), l.v8);
            l.v1288 = (((((l.v1288 as i64) >> 32) << 32) | ((1_i64 as u32) as i64)));
            return Some(if ((l.v1181.wrapping_sub(1_i64)) <= -3_i64) { 3143 } else { 3144 });
        }
        3143 => {
            let _ = free(&[0_i64]);
            return Some(3144);
        }
        3144 => {
            return Some(3145);
        }
        3145 => {
            l.v11 = l.s2;
            return Some(3146);
        }
        3146 => {
            l.v1295 = (((((l.v1295 as i64) >> 32) << 32) | ((l.v7 as u32) as i64)));
            l.v1289 = (((((l.v1289 as i64) >> 32) << 32) | ((l.v12 as u32) as i64)));
            return Some(if (0_i64 > 2_i64) { 3147 } else { 3152 });
        }
        3147 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v9);
            let _ = (l.s2, 0_i64);
            let _ = ((l.s2.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.s2.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.s2.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.s2.wrapping_add(32_i64)), 0_i64);
            let _ = ((l.s2.wrapping_add(40_i64)), 0_i64);
            l.v1273 = (l.v1292 as i64);
            let _ = (0_i64, 0_i64);
            let _ = (((l.ptr.wrapping_add(3_i64)).wrapping_add(0_i64)), 3_i64);
            let _ = (((l.ptr.wrapping_add(3_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v1266 as i64), 19_i64);
            let _ = ((l.v1267 as i64), 0_i64);
            let _ = (((l.v1267 as i64).wrapping_add(1_i64)), l.s2);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(1_i64)), 31_i64);
            let _ = (((l.v1266 as i64).wrapping_add(1_i64)), 906238099457_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 3148 } else { 3149 });
        }
        3148 => {
            let _ = (0_i64, 0_i64);
            return Some(3149);
        }
        3149 => {
            l.v1185 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 3150 } else { 3151 });
        }
        3150 => {
            l.v1185 = 0_i64;
            return Some(3151);
        }
        3151 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [0_i64, 0_i64]); 0_i64 });
            let _ = ((((l.v1284.wrapping_add(0_i64)) as u32) as i64), ((l.v1292 as i64).wrapping_add(0_i64)));
            l.v8 = (0_i64.wrapping_add(1_i64));
            let _ = ((l.size.wrapping_add(0_i64)), (0_i64.wrapping_add(0_i64)));
            return Some(3152);
        }
        3152 => {
            l.v1290 = (l.v9 as u64);
            let _ = qmemcpy(&[((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v1278, 24_i64]);
            l.v7 = (0_i64.wrapping_add(l.v6));
            l.v1232 = (l.v6.wrapping_add(83808_i64));
            return Some(if (l.v1232 != 0_i64) { 3153 } else { 3179 });
        }
        3153 => {
            l.v1186 = (l.v7.wrapping_add((48_i64.wrapping_mul(l.v1232))));
            l.v11 = 0_i64;
            return Some(3154);
        }
        3154 => {
            return Some(if (((l.v7.wrapping_add((l.v11.wrapping_add(16_i64)))) != l.v8) || (bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v7.wrapping_add((l.v11.wrapping_add(8_i64))))]); 0_i64 }), (0_i64.wrapping_add(0_i64)), 0_i64]) != 0_i64)) { 3155 } else { 3159 });
        }
        3155 => {
            l.v11 = (l.v11 as i64).wrapping_add(48_i64);
            return Some(if ((48_i64.wrapping_mul(l.v1232)) == l.v11) { 3156 } else { 3158 });
        }
        3156 => {
            return Some(3180);
        }
        3157 => {
            return Some(3158);
        }
        3158 => {
            return Some(3154);
        }
        3159 => {
            l.v9 = ((l.v1275 as i64).wrapping_add(0_i64));
            l.v12 = (((((l.v12 as i64) >> 32) << 32) | ((l.v1289 as u32) as i64)));
            return Some(3160);
        }
        _ => None,
    }
}

// split-helper 80/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=3160..3200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part79(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18cb10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18d620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7fdb60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_873aa0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_873d60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        3160 => {
            return Some(3161);
        }
        3161 => {
            return Some(if (((l.v7.wrapping_add(16_i64)) != l.v8) || (bcmp(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v7.wrapping_add(8_i64))]); 0_i64 }), (0_i64.wrapping_add(0_i64)), 0_i64]) != 0_i64)) { 3162 } else { 3166 });
        }
        3162 => {
            l.v7 = (l.v7 as i64).wrapping_add(48_i64);
            return Some(if (l.v7 == l.v1186) { 3163 } else { 3165 });
        }
        3163 => {
            return Some(3189);
        }
        3164 => {
            return Some(3165);
        }
        3165 => {
            return Some(3161);
        }
        3166 => {
            l.v1192 = (l.v7.wrapping_add(40_i64));
            return Some(if (l.v1192 == (l.v7.wrapping_add(24_i64))) { 3167 } else { 3168 });
        }
        3167 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = sub_18cb10(&[(0_i64.wrapping_add(24_i64))]);
            return Some(3168);
        }
        3168 => {
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            l.v1193 = (l.v7.wrapping_add(32_i64));
            l.v1194 = (80_i64.wrapping_mul(l.v1192));
            let _ = ((l.v1193.wrapping_add(l.v1194)), 0_i64);
            let _ = ((l.v1193.wrapping_add((l.v1194.wrapping_add(16_i64)))), 0_i64);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = qmemcpy(&[(l.v1193.wrapping_add((l.v1194.wrapping_add(24_i64)))), l.ptr, 32_i64]);
            let _ = ((l.v1193.wrapping_add((l.v1194.wrapping_add(56_i64)))), l.v1288);
            l.v1195 = (((((l.v1287 as i64).wrapping_add(0_i64)) as u32) as i64) as u32);
            let _ = ((l.v1193.wrapping_add((l.v1194.wrapping_add(60_i64)))), ((((l.v1287 as i64).wrapping_add(0_i64)) as u32) as i64));
            let _ = ((l.v1193.wrapping_add((l.v1194.wrapping_add(64_i64)))), ((((l.v1276 as i64).wrapping_add(0_i64)) as u32) as i64));
            let _ = ((l.v1193.wrapping_add((l.v1194.wrapping_add(68_i64)))), l.v12);
            let _ = ((l.v1193.wrapping_add((l.v1194.wrapping_add(72_i64)))), (l.v1284.wrapping_add(0_i64)));
            let _ = ((l.v1193.wrapping_add((l.v1194.wrapping_add(76_i64)))), 0_i64);
            let _ = ((l.v1193.wrapping_add((l.v1194.wrapping_add(77_i64)))), l.v1295);
            let _ = ((l.v7.wrapping_add(40_i64)), (l.v1192.wrapping_add(1_i64)));
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v9.wrapping_add(83976_i64))]); 0_i64 });
            let _ = sub_873aa0(&[0_i64]);
            return Some(if (l.v1291 == -1_i64) { 3169 } else { 3170 });
        }
        3169 => {
            let _ = sub_7fdb60(&[0_i64, (0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64]);
            return Some(3173);
        }
        3170 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 3171 } else { 3172 });
        }
        3171 => {
            let _ = sub_873d60(&[0_i64, 0_i64, (0_i64.wrapping_add(1_i64))]);
            return Some(3172);
        }
        3172 => {
            return Some(3173);
        }
        3173 => {
            l.v9 = (l.v1290 as i64);
            return Some(3174);
        }
        3174 => {
            return Some(if (l.v9 != 0_i64) { 3175 } else { 3177 });
        }
        3175 => {
            l.v532 = l.v1269;
            return Some(838);
        }
        3176 => {
            return Some(3177);
        }
        3177 => {
            return Some(841);
        }
        3178 => {
            return Some(3179);
        }
        3179 => {
            return Some(3180);
        }
        3180 => {
            return Some(if (l.v8 >= 0_i64) { 3181 } else { 3196 });
        }
        3181 => {
            return Some(if (l.v8 == 0_i64) { 3182 } else { 3190 });
        }
        3182 => {
            l.v1188 = 1_i64;
            l.v9 = ((l.v1275 as i64).wrapping_add(0_i64));
            l.v12 = (((((l.v12 as i64) >> 32) << 32) | ((l.v1289 as u32) as i64)));
            l.v6 = l.v1232;
            return Some(3183);
        }
        3183 => {
            return Some(if (l.v6 == (l.v9.wrapping_add(83792_i64))) { 3184 } else { 3185 });
        }
        3184 => {
            let _ = sub_18d620(&[(0_i64.wrapping_add(83792_i64))]);
            l.v7 = (0_i64.wrapping_add(l.v9));
            return Some(3185);
        }
        3185 => {
            l.v1189 = (48_i64.wrapping_mul(l.v6));
            l.v1190 = (l.v6.wrapping_add(1_i64));
            l.v1191 = (l.v6.wrapping_add(1_i64));
            let _ = ((l.v7.wrapping_add(l.v1189)), l.v8);
            let _ = ((l.v7.wrapping_add((l.v1189.wrapping_add(8_i64)))), l.v1188);
            let _ = ((l.v7.wrapping_add((l.v1189.wrapping_add(16_i64)))), l.v8);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = ((l.v7.wrapping_add((l.v1189.wrapping_add(24_i64)))), 0_i64);
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            let _ = ((l.v7.wrapping_add((l.v1189.wrapping_add(32_i64)))), 8_i64);
            let _ = ((l.v7.wrapping_add((l.v1189.wrapping_add(40_i64)))), 0_i64);
            let _ = ((l.v9.wrapping_add(83808_i64)), l.v1191);
            return Some(if (l.v1191 != 0_i64) { 3186 } else { 3188 });
        }
        3186 => {
            l.v1186 = (l.v7.wrapping_add((48_i64.wrapping_mul(l.v1190))));
            return Some(3160);
        }
        3187 => {
            return Some(3188);
        }
        3188 => {
            return Some(3189);
        }
        3189 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(3190);
        }
        3190 => {
            l.v1187 = sub_308640(&[0_i64, 0_i64]);
            l.v9 = ((l.v1275 as i64).wrapping_add(0_i64));
            l.v12 = (((((l.v12 as i64) >> 32) << 32) | ((l.v1289 as u32) as i64)));
            l.v6 = l.v1232;
            return Some(if (l.v1187 != 0_i64) { 3191 } else { 3193 });
        }
        3191 => {
            l.v1188 = l.v1187;
            let _ = memcpy(&[0_i64, (0_i64.wrapping_add(0_i64)), 0_i64]);
            return Some(3183);
        }
        3192 => {
            return Some(3193);
        }
        3193 => {
            return Some(3194);
        }
        3194 => {
            l.v1169 = (sub_16c973(&[0_i64, 0_i64]) as f64);
            return Some(3129);
        }
        3195 => {
            return Some(3196);
        }
        3196 => {
            return Some(3197);
        }
        3197 => {
            let _ = sub_16c9a0(&[0_i64, 0_i64, 0_i64]);
            return Some(3198);
        }
        3198 => {
            return Some(3199);
        }
        3199 => {
            return Some(if (l.v1174 == 1_i64) { 3200 } else { 3207 });
        }
        _ => None,
    }
}

// split-helper 81/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=3200..3240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part80(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_62cab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62e590 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_653b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_653e60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_873610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        3200 => {
            return Some(3201);
        }
        3201 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v1177 as i64), -1_i64])]) != 0_i64) { 3202 } else { 3206 });
        }
        3202 => {
            l.v215 = (l.v1170.wrapping_add(0_i64));
            return Some(if (l.v215 >= 0_i64) { 3203 } else { 3204 });
        }
        3203 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_load_si128(&[l.v1170])]));
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v215 = (l.v1170.wrapping_add(0_i64));
            return Some(3204);
        }
        3204 => {
            l.v215 = (((((l.v215 as i64) >> 8) << 8) | (((l.v215 & 1_i64) as u8) as i64)));
            let _ = ((l.v1170.wrapping_add(0_i64)), (l.v1171 as i64));
            let _ = (((l.v1170.wrapping_add(1_i64)).wrapping_add((l.v214 & (0_i64.wrapping_sub(16_i64))))), (l.v1171 as i64));
            l.v6 = ((l.v1275 as i64).wrapping_add(0_i64));
            let _ = ((((l.v1275 as i64).wrapping_add(0_i64)).wrapping_add(83880_i64)), _mm_sub_epi64(&[_mm_loadu_si128(&[(((l.v1275 as i64).wrapping_add(0_i64)).wrapping_add(83880_i64))]), _mm_shuffle_pd(&[_mm_cvtsi32_si128(&[l.v215]), 0_i64, 2_i64])]));
            l.v1182 = (32_i64.wrapping_mul(0_i64));
            l.v1183 = (l.v1170.wrapping_add(({ let _d = -16_i64; if _d == 0 { 0_i64 } else { l.v1182.wrapping_div(_d) } })));
            let _ = (0_i64, (l.v1182.wrapping_neg()));
            l.v214 = ((((l.v1287 as i64).wrapping_add(0_i64)) as u32) as i64);
            let _ = (((l.v1170.wrapping_add(-2_i64)).wrapping_add(0_i64)), ((((l.v1287 as i64).wrapping_add(0_i64)) as u32) as i64));
            let _ = (((l.v1183.wrapping_add(-2_i64)).wrapping_add(1_i64)), l.v8);
            let _ = (((l.v1183.wrapping_add(-1_i64)).wrapping_add(0_i64)), l.v1232);
            let _ = (((l.v1183.wrapping_add(-1_i64)).wrapping_add(1_i64)), l.v8);
            l.v1288 = (((((l.v1288 as i64) >> 32) << 32) | ((1_i64 as u32) as i64)));
            return Some(3145);
        }
        3205 => {
            return Some(3206);
        }
        3206 => {
            l.v1174 = 1_i64;
            return Some(3211);
        }
        3207 => {
            let _ = (0_i64, _mm_movemask_epi8(&[(l.v1177 as i64)]));
            return Some(if (0_i64 != 0_i64) { 3208 } else { 3210 });
        }
        3208 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (l.v214 & (l.v1176.wrapping_add(0_i64))));
            return Some(3201);
        }
        3209 => {
            return Some(3210);
        }
        3210 => {
            l.v1174 = 0_i64;
            return Some(3211);
        }
        3211 => {
            l.v11 = (l.v1175.wrapping_add((l.v1176.wrapping_add(16_i64))));
            l.v1175 = (l.v1175 as i64).wrapping_add(16_i64);
            l.v6 = ((l.v1275 as i64).wrapping_add(0_i64));
            return Some(3131);
        }
        3212 => {
            return Some(3131);
        }
        3213 => {
            return Some(3214);
        }
        3214 => {
            l.v1152 = ((l.v11.wrapping_add(96_i64)) as f64);
            return Some(3215);
        }
        3215 => {
            return Some(3216);
        }
        3216 => {
            l.v12 = (((((l.v12 as i64) >> 32) << 32) | ((fmin(&[fmax(&[(l.v1152 as i64), ((-2147483648.0_f64).to_bits() as i64)]), ((2147483647.0_f64).to_bits() as i64)]) as u32) as i64)));
            l.v1150 = (0_i64 != 0_i64);
            return Some(if ((((l.v1152 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64) != 2047_i64) { 3217 } else { 3223 });
        }
        3217 => {
            l.v1154 = (l.v6.wrapping_add(42656_i64));
            l.v1155 = (4616_i64.wrapping_mul((l.v6.wrapping_add(42664_i64))));
            return Some(3218);
        }
        3218 => {
            l.v1156 = l.v1155;
            return Some(if (l.v1155 == 0_i64) { 3219 } else { 3221 });
        }
        3219 => {
            return Some(3222);
        }
        3220 => {
            return Some(3221);
        }
        3221 => {
            l.v1155 = (l.v1155 as i64).wrapping_sub(4616_i64);
            l.v120 = ((if ((l.v1154.wrapping_add(4528_i64)) == l.v12) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v1154 = (l.v1154 as i64).wrapping_add(4616_i64);
            return Some(if (!((l.v120 as i64) != 0_i64)) { 3218 } else { 3222 });
        }
        3222 => {
            l.v1150 = ((if (l.v1156 != 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(3223);
        }
        3223 => {
            return Some(3082);
        }
        3224 => {
            return Some(3225);
        }
        3225 => {
            let _ = sub_62e590(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 3226 } else { 3228 });
        }
        3226 => {
            return Some(3059);
        }
        3227 => {
            return Some(3228);
        }
        3228 => {
            let _ = sub_653e60(&[0_i64]);
            return Some(3229);
        }
        3229 => {
            let _ = sub_62cab0(&[0_i64]);
            return Some(3230);
        }
        3230 => {
            let _ = sub_62cab0(&[0_i64]);
            return Some(3231);
        }
        3231 => {
            let _ = sub_62cab0(&[0_i64]);
            return Some(3232);
        }
        3232 => {
            let _ = sub_62cab0(&[0_i64]);
            return Some(3233);
        }
        3233 => {
            let _ = sub_62cab0(&[0_i64]);
            return Some(841);
        }
        3234 => {
            return Some(3235);
        }
        3235 => {
            return Some(3236);
        }
        3236 => {
            return Some(3237);
        }
        3237 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(3238);
        }
        3238 => {
            l.v1286 = (l.v1279 as i64);
            let _ = (0_i64, (l.v1278.wrapping_add(1_i64)));
            let _ = sub_653b00(&[0_i64]);
            let _ = sub_653b00(&[0_i64]);
            return Some(if (sub_873610(&[0_i64, 0_i64]) == 0_i64) { 3239 } else { 3241 });
        }
        3239 => {
            return Some(3037);
        }
        _ => None,
    }
}

// split-helper 82/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=3240..3280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part81(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13d0980 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_62cab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6490f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_653b30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_873610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a53 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab653 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        3240 => {
            return Some(3241);
        }
        3241 => {
            let _ = sub_6490f0(&[0_i64, ((0_i64.wrapping_add(0_i64)).wrapping_add(67136_i64)), 0_i64, 0_i64]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 3242 } else { 3253 });
        }
        3242 => {
            let _ = qmemcpy(&[l.v1278, ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64]);
            return Some(if ((((l.src.wrapping_add(0_i64)) as u8) as i64) != 7_i64) { 3243 } else { 3245 });
        }
        3243 => {
            return Some(3031);
        }
        3244 => {
            return Some(3245);
        }
        3245 => {
            let _ = sub_6490f0(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 3246 } else { 3248 });
        }
        3246 => {
            let _ = sub_653b30(&[0_i64]);
            return Some(3033);
        }
        3247 => {
            return Some(3248);
        }
        3248 => {
            let _ = qmemcpy(&[l.s2, ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 40_i64]);
            l.v1144 = (sub_873610(&[0_i64, 0_i64]) as i8);
            let _ = sub_62cab0(&[0_i64]);
            return Some(if (((((l.v1278.wrapping_add(0_i64)) as u8) as i64) == 0_i64) || ((sub_13d0980(&[0_i64, ((0_i64.wrapping_add(0_i64)).wrapping_add(69888_i64))]) != 0_i64) || ((l.v1144 as i64) != 1_i64))) { 3249 } else { 3251 });
        }
        3249 => {
            return Some(3033);
        }
        3250 => {
            return Some(3251);
        }
        3251 => {
            return Some(3036);
        }
        3252 => {
            return Some(3253);
        }
        3253 => {
            return Some(3039);
        }
        3254 => {
            return Some(3255);
        }
        3255 => {
            return Some(3256);
        }
        3256 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(3025);
        }
        3257 => {
            return Some(3258);
        }
        3258 => {
            return Some(3259);
        }
        3259 => {
            return Some(3260);
        }
        3260 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(3261);
        }
        3261 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(3262);
        }
        3262 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(3263);
        }
        3263 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(3256);
        }
        3264 => {
            return Some(3265);
        }
        3265 => {
            return Some(3266);
        }
        3266 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) >= 3_i64) { 3267 } else { 3274 });
        }
        3267 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) == 3_i64) { 3268 } else { 3269 });
        }
        3268 => {
            let _ = sub_3f795d(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            return Some(3273);
        }
        3269 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) == 4_i64) { 3270 } else { 3271 });
        }
        3270 => {
            let _ = sub_cd6a53(&[(0_i64.wrapping_add(1_i64))]);
            return Some(3272);
        }
        3271 => {
            let _ = sub_eab653(&[(0_i64.wrapping_add(1_i64))]);
            return Some(3272);
        }
        3272 => {
            return Some(3273);
        }
        3273 => {
            return Some(3274);
        }
        3274 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) >= 3_i64) { 3275 } else { 3282 });
        }
        3275 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) == 3_i64) { 3276 } else { 3277 });
        }
        3276 => {
            let _ = sub_3f795d(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            return Some(3281);
        }
        3277 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) == 4_i64) { 3278 } else { 3279 });
        }
        3278 => {
            let _ = sub_cd6a53(&[(0_i64.wrapping_add(1_i64))]);
            return Some(3280);
        }
        3279 => {
            let _ = sub_eab653(&[(0_i64.wrapping_add(1_i64))]);
            return Some(3280);
        }
        _ => None,
    }
}

// split-helper 83/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=3280..3320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part82(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9c9360 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a32d20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4a440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4f710 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        3280 => {
            return Some(3281);
        }
        3281 => {
            return Some(3282);
        }
        3282 => {
            let _ = sub_5946b0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_5946b0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_5946b0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_5946b0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add((l.v773 as i64))) == -1_i64) { 3283 } else { 3288 });
        }
        3283 => {
            l.v1018 = sub_a4f710(&[(0_i64.wrapping_add(26096_i64)), 0_i64, 0_i64]);
            return Some(if (l.v1018 != 0_i64) { 3284 } else { 3286 });
        }
        3284 => {
            return Some(3313);
        }
        3285 => {
            return Some(3286);
        }
        3286 => {
            return Some(3316);
        }
        3287 => {
            return Some(3288);
        }
        3288 => {
            l.v1007 = ((l.v773 as i64).wrapping_add(55528_i64));
            l.v1008 = ((l.v773 as i64).wrapping_add(55536_i64));
            let _ = (((l.v773 as i64).wrapping_add(55536_i64)), 0_i64);
            l.v6 = (l.v1007.wrapping_add((40_i64.wrapping_mul(l.v1008))));
            return Some(if (l.v1008 != 0_i64) { 3289 } else { 3301 });
        }
        3289 => {
            l.v1009 = (0_i64.wrapping_add((l.v773 as i64)));
            l.v1007 = (l.v1007 as i64).wrapping_add(40_i64);
            return Some(3290);
        }
        3290 => {
            return Some(if true { 3291 } else { 3300 });
        }
        3291 => {
            l.v1010 = (l.v1007.wrapping_sub(40_i64));
            return Some(if (l.v1010 == -1_i64) { 3292 } else { 3294 });
        }
        3292 => {
            return Some(3300);
        }
        3293 => {
            return Some(3294);
        }
        3294 => {
            l.v1011 = (l.v1007.wrapping_sub(40_i64));
            l.v1012 = (l.v1007.wrapping_sub(32_i64));
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            let _ = sub_9c9360(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v1007.wrapping_sub(40_i64)).wrapping_add(28_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v1007.wrapping_sub(40_i64)).wrapping_add(32_i64))]); 0_i64 })]);
            return Some(if (l.v1010 != 0_i64) { 3295 } else { 3296 });
        }
        3295 => {
            let _ = free(&[0_i64]);
            return Some(3296);
        }
        3296 => {
            l.v1007 = (l.v1007 as i64).wrapping_add(40_i64);
            l.v120 = ((if ((l.v1011.wrapping_add(40_i64)) == l.v6) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v773 = (((l.v1275 as i64).wrapping_add(0_i64)) as u64);
            return Some(if ((l.v120 as i64) != 0_i64) { 3297 } else { 3299 });
        }
        3297 => {
            return Some(3308);
        }
        3298 => {
            return Some(3299);
        }
        3299 => {
            return Some(3290);
        }
        3300 => {
            return Some(3301);
        }
        3301 => {
            return Some(if (l.v6 != l.v1007) { 3302 } else { 3307 });
        }
        3302 => {
            l.v1013 = (({ let _d = 0_i64; if _d == 0 { 0_i64 } else { (l.v6.wrapping_sub(l.v1007)).wrapping_div(_d) } }) as u64);
            l.v1014 = (l.v1007.wrapping_add(8_i64));
            l.v6 = 0_i64;
            return Some(3303);
        }
        3303 => {
            return Some(if ((l.v1014.wrapping_sub(1_i64)) != 0_i64) { 3304 } else { 3305 });
        }
        3304 => {
            let _ = free(&[0_i64]);
            return Some(3305);
        }
        3305 => {
            l.v1014 = (l.v1014 as i64).wrapping_add(5_i64);
            l.v1013 = (l.v1013 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v1013 as i64) != 0_i64) { 3303 } else { 3306 });
        }
        3306 => {
            return Some(3307);
        }
        3307 => {
            return Some(3308);
        }
        3308 => {
            l.v1015 = sub_a4a440(&[(0_i64.wrapping_add(26120_i64)), 0_i64, 0_i64]);
            return Some(if (l.v1015 == 0_i64) { 3309 } else { 3311 });
        }
        3309 => {
            return Some(3316);
        }
        3310 => {
            return Some(3311);
        }
        3311 => {
            l.v1016 = (l.v1015 as u64);
            l.v1017 = (((l.v773 as i64).wrapping_add(26208_i64)) as u64);
            return Some(if ((l.v1016 as i64) < (l.v1017 as i64)) { 3312 } else { 3567 });
        }
        3312 => {
            // field: EntrypointRequest::payload_arg (u64 @ +32)
            l.v1018 = (((l.v773 as i64).wrapping_add(26200_i64)).wrapping_add((32_i64.wrapping_mul((l.v1016 as i64)))));
            return Some(3313);
        }
        3313 => {
            let _ = sub_a32d20(&[0_i64, 0_i64]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != 0_i64) { 3314 } else { 3315 });
        }
        3314 => {
            let _ = free(&[((0_i64.wrapping_add(0_i64)).wrapping_add(1_i64))]);
            return Some(3315);
        }
        3315 => {
            return Some(3316);
        }
        3316 => {
            l.v1019 = (((((l.v1276 as i64).wrapping_add(0_i64)).wrapping_add(160_i64)) ^ -9223372036854775808_i64) as u64);
            return Some(match (l.v1019 as i64) {
                0_i64 => 3318, /* unrecovered variant at 0x863ca0 */
                _ => 3327, /* unrecovered default arm at 0x863ca0 */
            });
        }
        3317 => {
            return Some(3318);
        }
        3318 => {
            l.v1021 = ((((l.v1276 as i64).wrapping_add(0_i64)).wrapping_add(168_i64)) as f64);
            return Some(3555);
        }
        3319 => {
            return Some(3320);
        }
        _ => None,
    }
}

// split-helper 84/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=3320..3360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part83(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7c7f40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        3320 => {
            l.v1021 = ((((l.v1276 as i64).wrapping_add(0_i64)).wrapping_add(168_i64)) as f64);
            return Some(3555);
        }
        3321 => {
            return Some(3322);
        }
        3322 => {
            l.v1020 = ((((l.v1276 as i64).wrapping_add(0_i64)).wrapping_add(176_i64)) as u64);
            return Some(if ((((l.v1276 as i64).wrapping_add(0_i64)).wrapping_add(168_i64)) != 0_i64) { 3323 } else { 3324 });
        }
        3323 => {
            l.v1021 = ((l.v1020 as i64) as f64);
            return Some(3325);
        }
        3324 => {
            l.v1022 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v1020 as i64), 0_i64]), 0_i64]) as i128);
            l.v1021 = (((_mm_unpackhi_pd(&[(l.v1022 as i64), (l.v1022 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v1022 as i64).wrapping_add(0_i64)))) as f64);
            return Some(3325);
        }
        3325 => {
            return Some(3555);
        }
        3326 => {
            return Some(3327);
        }
        3327 => {
            return Some(3328);
        }
        3328 => {
            let _ = sub_7c7f40(&[0_i64, 0_i64]);
            let _ = sub_5946b0(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v773 as i64).wrapping_add(24704_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v1032 = ((l.ptr.wrapping_add(0_i64)) as i128);
            let _ = (((l.v773 as i64).wrapping_add(24720_i64)), (l.ptr.wrapping_add(1_i64)));
            let _ = (((l.v773 as i64).wrapping_add(24704_i64)), (l.v1032 as i64));
            let _ = (((l.v773 as i64).wrapping_add(57407_i64)), 0_i64);
            let _ = (((l.v773 as i64).wrapping_add(54312_i64)), 0_i64);
            l.v1033 = (((l.v1276 as i64).wrapping_add(0_i64)) as f64);
            l.v1034 = ((((l.v1276 as i64).wrapping_add(0_i64)) ^ -9223372036854775808_i64) as u64);
            return Some(if ((l.v1034 as i64) == 4_i64) { 3329 } else { 3330 });
        }
        3329 => {
            l.v1035 = ((((l.v1276 as i64).wrapping_add(0_i64)).wrapping_add(8_i64)) as f64);
            return Some(3339);
        }
        3330 => {
            return Some(if ((l.v1034 as i64) == 3_i64) { 3331 } else { 3332 });
        }
        3331 => {
            l.v1035 = ((((l.v1276 as i64).wrapping_add(0_i64)).wrapping_add(8_i64)) as f64);
            return Some(3338);
        }
        3332 => {
            l.v1035 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v1034 as i64) == 2_i64) { 3333 } else { 3337 });
        }
        3333 => {
            l.v1036 = ((((l.v1276 as i64).wrapping_add(0_i64)).wrapping_add(16_i64)) as u64);
            return Some(if ((((l.v1276 as i64).wrapping_add(0_i64)).wrapping_add(8_i64)) != 0_i64) { 3334 } else { 3335 });
        }
        3334 => {
            l.v1035 = ((l.v1036 as i64) as f64);
            return Some(3336);
        }
        3335 => {
            l.v1037 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v1036 as i64), 0_i64]), 0_i64]) as i128);
            l.v1035 = (((_mm_unpackhi_pd(&[(l.v1037 as i64), (l.v1037 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v1037 as i64).wrapping_add(0_i64)))) as f64);
            return Some(3336);
        }
        3336 => {
            return Some(3337);
        }
        3337 => {
            return Some(3338);
        }
        3338 => {
            return Some(3339);
        }
        3339 => {
            l.v1038 = (((l.v1276 as i64).wrapping_add(0_i64)).wrapping_add(160_i64));
            l.v1039 = ((l.v773 as i64).wrapping_add(57409_i64));
            l.v1040 = (((l.v773 as i64).wrapping_add(42672_i64)) as i32);
            return Some(if ((l.v1040 as i64) != 1_i64) { 3340 } else { 3342 });
        }
        3340 => {
            return Some(3513);
        }
        3341 => {
            return Some(3342);
        }
        3342 => {
            l.v1030 = ((l.v773 as i64).wrapping_add(42676_i64));
            l.v1031 = (((l.v773 as i64).wrapping_add(42656_i64)).wrapping_sub(4616_i64));
            l.v1041 = (4616_i64.wrapping_mul(((l.v773 as i64).wrapping_add(42664_i64))));
            return Some(3343);
        }
        3343 => {
            return Some(if (l.v1041 == 0_i64) { 3344 } else { 3346 });
        }
        3344 => {
            return Some(3513);
        }
        3345 => {
            return Some(3346);
        }
        3346 => {
            l.v1042 = (l.v1031.wrapping_add(4616_i64));
            l.v1041 = (l.v1041 as i64).wrapping_sub(4616_i64);
            l.v120 = ((if ((l.v1031.wrapping_add(9144_i64)) == l.v1030) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v1031 = (l.v1031 as i64).wrapping_add(4616_i64);
            return Some(if (!((l.v120 as i64) != 0_i64)) { 3343 } else { 3347 });
        }
        3347 => {
            return Some(if ((l.v1042.wrapping_add(4550_i64)) != 0_i64) { 3348 } else { 3512 });
        }
        3348 => {
            return Some(if ((l.v1035 as i64) == ((2.0_f64).to_bits() as i64)) { 3349 } else { 3351 });
        }
        3349 => {
            return Some(3517);
        }
        3350 => {
            return Some(3351);
        }
        3351 => {
            return Some(3352);
        }
        3352 => {
            l.v1043 = l.v1288;
            l.v1044 = (5_i64 as u64);
            return Some(if ((l.v1288 ^ -9223372036854775808_i64) < 10_i64) { 3353 } else { 3354 });
        }
        3353 => {
            l.v1044 = ((l.v1288 ^ -9223372036854775808_i64) as u64);
            return Some(3354);
        }
        3354 => {
            return Some(match (l.v1044 as i64) {
                0_i64 => 3356, /* unrecovered variant at 0x863ca0 */
                _ => 3390, /* unrecovered default arm at 0x863ca0 */
            });
        }
        3355 => {
            return Some(3356);
        }
        3356 => {
            return Some(3385);
        }
        3357 => {
            return Some(3358);
        }
        3358 => {
            return Some(if ((((l.v1276 as i64).wrapping_add(0_i64)).wrapping_add(88_i64)) == 0_i64) { 3359 } else { 3361 });
        }
        3359 => {
            return Some(3385);
        }
        _ => None,
    }
}

// split-helper 85/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=3360..3400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part84(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        3360 => {
            return Some(3361);
        }
        3361 => {
            return Some(3391);
        }
        3362 => {
            return Some(3363);
        }
        3363 => {
            l.v1084 = ((((l.v1276 as i64).wrapping_add(0_i64)).wrapping_add(96_i64)) as u64);
            return Some(if ((((l.v1276 as i64).wrapping_add(0_i64)).wrapping_add(88_i64)) != 0_i64) { 3364 } else { 3365 });
        }
        3364 => {
            l.v1086 = ((l.v1084 as i64) as f64);
            return Some(3366);
        }
        3365 => {
            l.v1085 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v1084 as i64), 0_i64]), 0_i64]) as i128);
            l.v1086 = (((_mm_unpackhi_pd(&[(l.v1085 as i64), (l.v1085 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v1085 as i64).wrapping_add(0_i64)))) as f64);
            return Some(3366);
        }
        3366 => {
            return Some(if ((l.v1086 as i64) == ((0.0_f64).to_bits() as i64)) { 3367 } else { 3369 });
        }
        3367 => {
            return Some(3385);
        }
        3368 => {
            return Some(3369);
        }
        3369 => {
            return Some(3391);
        }
        3370 => {
            return Some(3371);
        }
        3371 => {
            return Some(if ((((l.v1276 as i64).wrapping_add(0_i64)).wrapping_add(88_i64)) == ((0.0_f64).to_bits() as i64)) { 3372 } else { 3374 });
        }
        3372 => {
            return Some(3385);
        }
        3373 => {
            return Some(3374);
        }
        3374 => {
            return Some(3391);
        }
        3375 => {
            return Some(3376);
        }
        3376 => {
            return Some(if ((((l.v1276 as i64).wrapping_add(0_i64)).wrapping_add(88_i64)) != ((0.0_f64).to_bits() as i64)) { 3377 } else { 3379 });
        }
        3377 => {
            return Some(3391);
        }
        3378 => {
            return Some(3379);
        }
        3379 => {
            return Some(3385);
        }
        3380 => {
            return Some(3381);
        }
        3381 => {
            return Some(if ((l.v1288.wrapping_add(((if (l.v1043 == -1_i64) { 1_i64 } else { 0_i64 }).wrapping_add(2_i64)))) != 0_i64) { 3382 } else { 3384 });
        }
        3382 => {
            return Some(3391);
        }
        3383 => {
            return Some(3384);
        }
        3384 => {
            return Some(3385);
        }
        3385 => {
            l.v1045 = (((l.v773 as i64).wrapping_add(34040_i64)) as i8);
            return Some(if ((l.v1045 as i64) == 2_i64) { 3386 } else { 3387 });
        }
        3386 => {
            l.v1045 = (2_i64 as i8);
            return Some(3388);
        }
        3387 => {
            l.v6 = ((l.v773 as i64).wrapping_add(34032_i64));
            return Some(3388);
        }
        3388 => {
            return Some(3507);
        }
        3389 => {
            return Some(3390);
        }
        3390 => {
            return Some(3391);
        }
        3391 => {
            l.v1045 = (2_i64 as i8);
            return Some(if ((l.v1040 as i64) == 0_i64) { 3392 } else { 3394 });
        }
        3392 => {
            return Some(3507);
        }
        3393 => {
            return Some(3394);
        }
        3394 => {
            l.v1051 = (((l.v773 as i64).wrapping_add(42676_i64)) as i32);
            l.v1052 = (((l.v773 as i64).wrapping_add(42656_i64)).wrapping_sub(4616_i64));
            l.v1053 = (4616_i64.wrapping_mul(((l.v773 as i64).wrapping_add(42664_i64))));
            return Some(3396);
        }
        3395 => {
            return Some(3396);
        }
        3396 => {
            return Some(3397);
        }
        3397 => {
            return Some(if (l.v1053 == 0_i64) { 3398 } else { 3400 });
        }
        3398 => {
            return Some(3507);
        }
        3399 => {
            return Some(3400);
        }
        _ => None,
    }
}

// split-helper 86/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=3400..3440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part85(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7cca0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        3400 => {
            l.v1054 = (l.v1052.wrapping_add(4616_i64));
            l.v1053 = (l.v1053 as i64).wrapping_sub(4616_i64);
            l.v120 = ((if ((l.v1052.wrapping_add(9144_i64)) == (l.v1051 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v1052 = (l.v1052 as i64).wrapping_add(4616_i64);
            return Some(if (!((l.v120 as i64) != 0_i64)) { 3397 } else { 3401 });
        }
        3401 => {
            return Some(match (l.v1044 as i64) {
                0_i64 => 3403, /* unrecovered variant at 0x863ca0 */
                _ => 3433, /* unrecovered default arm at 0x863ca0 */
            });
        }
        3402 => {
            return Some(3403);
        }
        3403 => {
            return Some(3507);
        }
        3404 => {
            return Some(3405);
        }
        3405 => {
            return Some(if ((((l.v1276 as i64).wrapping_add(0_i64)).wrapping_add(88_i64)) != 0_i64) { 3406 } else { 3408 });
        }
        3406 => {
            return Some(3434);
        }
        3407 => {
            return Some(3408);
        }
        3408 => {
            return Some(3507);
        }
        3409 => {
            return Some(3410);
        }
        3410 => {
            l.v1099 = ((((l.v1276 as i64).wrapping_add(0_i64)).wrapping_add(96_i64)) as u64);
            return Some(if ((((l.v1276 as i64).wrapping_add(0_i64)).wrapping_add(88_i64)) != 0_i64) { 3411 } else { 3412 });
        }
        3411 => {
            l.v1101 = ((l.v1099 as i64) as f64);
            return Some(3413);
        }
        3412 => {
            l.v1100 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v1099 as i64), 0_i64]), 0_i64]) as i128);
            l.v1101 = (((_mm_unpackhi_pd(&[(l.v1100 as i64), (l.v1100 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v1100 as i64).wrapping_add(0_i64)))) as f64);
            return Some(3413);
        }
        3413 => {
            return Some(if ((l.v1101 as i64) != ((0.0_f64).to_bits() as i64)) { 3414 } else { 3416 });
        }
        3414 => {
            return Some(3434);
        }
        3415 => {
            return Some(3416);
        }
        3416 => {
            return Some(3507);
        }
        3417 => {
            return Some(3418);
        }
        3418 => {
            return Some(if ((((l.v1276 as i64).wrapping_add(0_i64)).wrapping_add(88_i64)) != ((0.0_f64).to_bits() as i64)) { 3419 } else { 3421 });
        }
        3419 => {
            return Some(3434);
        }
        3420 => {
            return Some(3421);
        }
        3421 => {
            return Some(3507);
        }
        3422 => {
            return Some(3423);
        }
        3423 => {
            return Some(if ((((l.v1276 as i64).wrapping_add(0_i64)).wrapping_add(88_i64)) != ((0.0_f64).to_bits() as i64)) { 3424 } else { 3426 });
        }
        3424 => {
            return Some(3434);
        }
        3425 => {
            return Some(3426);
        }
        3426 => {
            return Some(3507);
        }
        3427 => {
            return Some(3428);
        }
        3428 => {
            return Some(if ((l.v1288.wrapping_add(((if (l.v1043 == -1_i64) { 1_i64 } else { 0_i64 }).wrapping_add(2_i64)))) != 0_i64) { 3429 } else { 3431 });
        }
        3429 => {
            return Some(3434);
        }
        3430 => {
            return Some(3431);
        }
        3431 => {
            return Some(3507);
        }
        3432 => {
            return Some(3433);
        }
        3433 => {
            return Some(3434);
        }
        3434 => {
            l.v1096 = sub_b7cca0(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v1096 != 0_i64) { 3435 } else { 3505 });
        }
        3435 => {
            l.v1097 = (((l.v1275 as i64).wrapping_add(0_i64)).wrapping_add(42544_i64));
            return Some(if ((l.v1097.wrapping_add(1136_i64)) == -1_i64) { 3436 } else { 3437 });
        }
        3436 => {
            l.v1098 = 6_i64;
            return Some(3438);
        }
        3437 => {
            l.v1098 = ((if ((l.v1097.wrapping_add(1152_i64)) == 0_i64) { 1_i64 } else { 0_i64 }).wrapping_add((l.v1097.wrapping_add(1152_i64))));
            return Some(3438);
        }
        3438 => {
            l.v1033 = (((l.v1276 as i64).wrapping_add(0_i64)) as f64);
            return Some(if (l.v1096 == -9223372036854775801_i64) { 3439 } else { 3504 });
        }
        3439 => {
            l.v1102 = (l.v1096.wrapping_add(3_i64));
            return Some(if (l.v1102 != 0_i64) { 3440 } else { 3472 });
        }
        _ => None,
    }
}

// split-helper 87/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=3440..3480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part86(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7cca0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        3440 => {
            l.v1103 = (l.v1096.wrapping_add(2_i64));
            l.v1104 = (40_i64.wrapping_mul(l.v1102));
            l.v6 = 0_i64;
            l.v1105 = (_mm_loadl_epi64(&[0_i64]) as i128);
            l.v1106 = 0_i64;
            l.v1107 = 0_i64;
            l.v1108 = 0_i64;
            l.v1109 = (0_i64 as u64);
            return Some(3441);
        }
        3441 => {
            return Some(if true { 3442 } else { 3470 });
        }
        3442 => {
            return Some(if (((l.v1098 | (l.v1109 as i64)).wrapping_shr((32_i64 as u32))) != 0_i64) { 3443 } else { 3444 });
        }
        3443 => {
            l.v1111 = l.v1108;
            return Some(3445);
        }
        3444 => {
            l.v1111 = ({ let _d = l.v1098; if _d == 0 { 0_i64 } else { (l.v1109 as i64).wrapping_rem(_d) } });
            return Some(3445);
        }
        3445 => {
            return Some(if (l.v1111 != 0_i64) { 3446 } else { 3448 });
        }
        3446 => {
            return Some(3464);
        }
        3447 => {
            return Some(3448);
        }
        3448 => {
            l.v1112 = (((l.v1103.wrapping_add(l.v1106)) ^ -9223372036854775808_i64) as u64);
            return Some(if ((l.v1112 as i64) == 4_i64) { 3449 } else { 3451 });
        }
        3449 => {
            return Some(3470);
        }
        3450 => {
            return Some(3451);
        }
        3451 => {
            return Some(if ((l.v1112 as i64) == 3_i64) { 3452 } else { 3454 });
        }
        3452 => {
            l.v1110 = ((l.v1103.wrapping_add((l.v1106.wrapping_add(8_i64)))) as f64);
            return Some(3459);
        }
        3453 => {
            return Some(3454);
        }
        3454 => {
            return Some(if ((l.v1112 as i64) == 2_i64) { 3455 } else { 3463 });
        }
        3455 => {
            l.v1113 = ((l.v1103.wrapping_add((l.v1106.wrapping_add(16_i64)))) as u64);
            return Some(if ((l.v1103.wrapping_add((l.v1106.wrapping_add(8_i64)))) != 0_i64) { 3456 } else { 3457 });
        }
        3456 => {
            l.v1110 = ((l.v1113 as i64) as f64);
            return Some(3458);
        }
        3457 => {
            l.v1114 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v1113 as i64), (l.v1105 as i64)]), 0_i64]) as i128);
            l.v1110 = (((_mm_unpackhi_pd(&[(l.v1114 as i64), (l.v1114 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v1114 as i64).wrapping_add(0_i64)))) as f64);
            return Some(3458);
        }
        3458 => {
            return Some(3459);
        }
        3459 => {
            return Some(if ((l.v1110 as i64) == (l.v1054.wrapping_add(4528_i64))) { 3460 } else { 3462 });
        }
        3460 => {
            l.v6 = (l.v1107.wrapping_add(1_i64));
            return Some(3473);
        }
        3461 => {
            return Some(3462);
        }
        3462 => {
            return Some(3463);
        }
        3463 => {
            l.v1107 = (l.v1107 as i64).wrapping_add(1_i64) as i64;
            return Some(3464);
        }
        3464 => {
            l.v1106 = (l.v1106 as i64).wrapping_add(40_i64);
            return Some(if (0_i64 == l.v1098) { 3465 } else { 3466 });
        }
        3465 => {
            l.v1108 = 0_i64;
            return Some(3466);
        }
        3466 => {
            l.v1109 = (l.v1109 as i64).wrapping_add(1_i64) as u64;
            return Some(if (l.v1104 == l.v1106) { 3467 } else { 3469 });
        }
        3467 => {
            return Some(3473);
        }
        3468 => {
            return Some(3469);
        }
        3469 => {
            return Some(3441);
        }
        3470 => {
            l.v1110 = ((l.v1103.wrapping_add((l.v1106.wrapping_add(8_i64)))) as f64);
            return Some(3459);
        }
        3471 => {
            return Some(3472);
        }
        3472 => {
            l.v6 = 0_i64;
            return Some(3473);
        }
        3473 => {
            l.v1130 = sub_b7cca0(&[0_i64, 0_i64, 0_i64]);
            l.v1131 = 0_i64;
            return Some(if (l.v1130 != 0_i64) { 3474 } else { 3475 });
        }
        3474 => {
            l.v1131 = l.v1130;
            return Some(3475);
        }
        3475 => {
            l.v1132 = (5_i64 as u64);
            return Some(if ((l.v1131 ^ -9223372036854775808_i64) < 10_i64) { 3476 } else { 3477 });
        }
        3476 => {
            l.v1132 = ((l.v1131 ^ -9223372036854775808_i64) as u64);
            return Some(3477);
        }
        3477 => {
            l.v1033 = (((l.v1276 as i64).wrapping_add(0_i64)) as f64);
            return Some(match (l.v1132 as i64) {
                0_i64 => 3479, /* unrecovered variant at 0x863ca0 */
                _ => 3501, /* unrecovered default arm at 0x863ca0 */
            });
        }
        3478 => {
            return Some(3479);
        }
        3479 => {
            return Some(3495);
        }
        _ => None,
    }
}

// split-helper 88/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=3480..3520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part87(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        3480 => {
            return Some(3481);
        }
        3481 => {
            l.v1045 = ((l.v1131.wrapping_add(8_i64)) as i8);
            return Some(3503);
        }
        3482 => {
            return Some(3483);
        }
        3483 => {
            l.v1133 = ((l.v1131.wrapping_add(2_i64)) as u64);
            return Some(if ((l.v1131.wrapping_add(8_i64)) != 0_i64) { 3484 } else { 3485 });
        }
        3484 => {
            l.v1135 = ((l.v1133 as i64) as f64);
            return Some(3486);
        }
        3485 => {
            l.v1134 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v1133 as i64), 0_i64]), 0_i64]) as i128);
            l.v1135 = (((_mm_unpackhi_pd(&[(l.v1134 as i64), (l.v1134 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v1134 as i64).wrapping_add(0_i64)))) as f64);
            return Some(3486);
        }
        3486 => {
            l.v1045 = ((if ((l.v1135 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as i8);
            l.v1033 = (((l.v1276 as i64).wrapping_add(0_i64)) as f64);
            return Some(3503);
        }
        3487 => {
            return Some(3488);
        }
        3488 => {
            return Some(if ((l.v1131.wrapping_add(2_i64)) == ((0.0_f64).to_bits() as i64)) { 3489 } else { 3491 });
        }
        3489 => {
            return Some(3495);
        }
        3490 => {
            return Some(3491);
        }
        3491 => {
            l.v1045 = (1_i64 as i8);
            return Some(3503);
        }
        3492 => {
            return Some(3493);
        }
        3493 => {
            return Some(if ((l.v1131.wrapping_add(1_i64)) == ((0.0_f64).to_bits() as i64)) { 3494 } else { 3496 });
        }
        3494 => {
            return Some(3495);
        }
        3495 => {
            l.v1045 = (0_i64 as i8);
            return Some(3497);
        }
        3496 => {
            l.v1045 = (1_i64 as i8);
            return Some(3497);
        }
        3497 => {
            return Some(3503);
        }
        3498 => {
            return Some(3499);
        }
        3499 => {
            l.v1045 = ((if ((l.v1131.wrapping_add(((8_i64.wrapping_mul((if (l.v1131 == -1_i64) { 1_i64 } else { 0_i64 }))).wrapping_add(16_i64)))) != 0_i64) { 1_i64 } else { 0_i64 }) as i8);
            return Some(3503);
        }
        3500 => {
            return Some(3501);
        }
        3501 => {
            l.v1045 = (1_i64 as i8);
            l.v1033 = (((l.v1276 as i64).wrapping_add(0_i64)) as f64);
            return Some(3503);
        }
        3502 => {
            return Some(3503);
        }
        3503 => {
            return Some(3504);
        }
        3504 => {
            return Some(3506);
        }
        3505 => {
            l.v1033 = (((l.v1276 as i64).wrapping_add(0_i64)) as f64);
            return Some(3506);
        }
        3506 => {
            return Some(3507);
        }
        3507 => {
            l.v1055 = (2_i64 as i8);
            return Some(if (((l.v1033 as i64).wrapping_add(40_i64)) == -9223372036854775807_i64) { 3508 } else { 3509 });
        }
        3508 => {
            l.v1055 = ((if ((((l.v1033 as i64).wrapping_add(48_i64)) & 1_i64) == 0_i64) { 1_i64 } else { 0_i64 }) as i8);
            return Some(3509);
        }
        3509 => {
            l.v773 = (((l.v1275 as i64).wrapping_add(0_i64)) as u64);
            let _ = ((((l.v1275 as i64).wrapping_add(0_i64)).wrapping_add(34032_i64)), l.v6);
            let _ = (((l.v773 as i64).wrapping_add(34040_i64)), (l.v1045 as i64));
            let _ = (((l.v773 as i64).wrapping_add(34093_i64)), 1_i64);
            let _ = (((l.v773 as i64).wrapping_add(34102_i64)), (l.v1055 as i64));
            let _ = (((l.v773 as i64).wrapping_add(34097_i64)), 0_i64);
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v773 as i64).wrapping_add(36224_i64))]); 0_i64 });
            let _ = (((l.v773 as i64).wrapping_add(36442_i64)), 1_i64);
            l.v1056 = ((((l.v773 as i64).wrapping_add(36312_i64)).wrapping_add(((5000.0_f64).to_bits() as i64))) as f64);
            let _ = (((l.v773 as i64).wrapping_add(34128_i64)), 1_i64);
            let _ = (((l.v773 as i64).wrapping_add(34136_i64)), (l.v1056 as i64));
            l.v1050 = (1_i64 as i8);
            return Some(3511);
        }
        3510 => {
            return Some(3511);
        }
        3511 => {
            return Some(3530);
        }
        3512 => {
            return Some(3513);
        }
        3513 => {
            return Some(if (((l.v1035 as i64) != ((2.0_f64).to_bits() as i64)) && (l.v1039 != 0_i64)) { 3514 } else { 3516 });
        }
        3514 => {
            return Some(3352);
        }
        3515 => {
            return Some(3516);
        }
        3516 => {
            return Some(3517);
        }
        3517 => {
            return Some(if ((l.v1035 as i64) == ((1.0_f64).to_bits() as i64)) { 3518 } else { 3529 });
        }
        3518 => {
            let _ = (((l.v773 as i64).wrapping_add(34088_i64)), 0_i64);
            let _ = (((l.v773 as i64).wrapping_add(34097_i64)), 0_i64);
            let _ = (((l.v773 as i64).wrapping_add(36441_i64)), 257_i64);
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v773 as i64).wrapping_add(36224_i64))]); 0_i64 });
            l.v1046 = (1_i64 as i8);
            return Some(if ((l.v1040 as i64) != 0_i64) { 3519 } else { 3526 });
        }
        3519 => {
            l.v1030 = ((l.v773 as i64).wrapping_add(42656_i64));
            l.v1039 = (4616_i64.wrapping_mul(((l.v773 as i64).wrapping_add(42664_i64))));
            return Some(3520);
        }
        _ => None,
    }
}

// split-helper 89/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=3520..3560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part88(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a61f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7c7f40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        3520 => {
            return Some(if (l.v1039 != 0_i64) { 3521 } else { 3525 });
        }
        3521 => {
            l.v1039 = (l.v1039 as i64).wrapping_sub(4616_i64);
            l.v120 = ((if ((l.v1030.wrapping_add(4528_i64)) == ((l.v773 as i64).wrapping_add(42676_i64))) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v1030 = (l.v1030 as i64).wrapping_add(4616_i64);
            return Some(if ((l.v120 as i64) != 0_i64) { 3522 } else { 3524 });
        }
        3522 => {
            l.v1046 = (0_i64 as i8);
            return Some(3525);
        }
        3523 => {
            return Some(3524);
        }
        3524 => {
            return Some(3520);
        }
        3525 => {
            return Some(3526);
        }
        3526 => {
            l.v1047 = ((l.v773 as i64).wrapping_add(35112_i64));
            return Some(if (l.v1047 == ((l.v773 as i64).wrapping_add(35096_i64))) { 3527 } else { 3528 });
        }
        3527 => {
            let _ = sub_1a61f0(&[(0_i64.wrapping_add(35096_i64)), 0_i64, 0_i64, 0_i64]);
            l.v1033 = (((l.v1276 as i64).wrapping_add(0_i64)) as f64);
            return Some(3528);
        }
        3528 => {
            l.v1048 = ((l.v773 as i64).wrapping_add(35104_i64));
            l.v1049 = (48_i64.wrapping_mul(l.v1047));
            let _ = ((l.v1048.wrapping_add(l.v1049)), 12_i64);
            let _ = ((l.v1048.wrapping_add((l.v1049.wrapping_add(8_i64)))), (l.v1046 as i64));
            let _ = (((l.v773 as i64).wrapping_add(35112_i64)), (l.v1047.wrapping_add(1_i64)));
            return Some(3529);
        }
        3529 => {
            l.v1050 = (0_i64 as i8);
            return Some(3530);
        }
        3530 => {
            l.v1057 = ((l.v1033 as i64) as f64);
            let _ = sub_7c7f40(&[0_i64, 0_i64]);
            let _ = sub_7c7f40(&[(0_i64.wrapping_add(2_i64)), 0_i64]);
            let _ = sub_7c7f40(&[0_i64, (0_i64.wrapping_add(120_i64))]);
            let _ = sub_7c7f40(&[0_i64, 0_i64]);
            return Some(if (((l.v773 as i64).wrapping_add(56496_i64)) != 255_i64) { 3531 } else { 3532 });
        }
        3531 => {
            let _ = sub_5946b0(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v773 as i64).wrapping_add(56496_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_5946b0(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v773 as i64).wrapping_add(56528_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_5946b0(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v773 as i64).wrapping_add(56560_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_5946b0(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v773 as i64).wrapping_add(56592_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(3532);
        }
        3532 => {
            let _ = qmemcpy(&[((l.v773 as i64).wrapping_add(56592_i64)), l.v1268, 32_i64]);
            let _ = (((l.v773 as i64).wrapping_add(56576_i64)), (l.v1267 as i64));
            let _ = (((l.v773 as i64).wrapping_add(56560_i64)), (l.v1266 as i64));
            l.v1078 = ((l.ptr.wrapping_add(0_i64)) as i128);
            l.v1079 = ((l.ptr.wrapping_add(1_i64)) as i128);
            l.v1080 = ((l.ptr.wrapping_add(2_i64)) as i128);
            let _ = (((l.v773 as i64).wrapping_add(56544_i64)), (l.ptr.wrapping_add(3_i64)));
            let _ = (((l.v773 as i64).wrapping_add(56528_i64)), (l.v1080 as i64));
            let _ = (((l.v773 as i64).wrapping_add(56512_i64)), (l.v1079 as i64));
            let _ = (((l.v773 as i64).wrapping_add(56496_i64)), (l.v1078 as i64));
            return Some(if ((l.v1050 as i64) != 0_i64) { 3533 } else { 3537 });
        }
        3533 => {
            let _ = (((l.v773 as i64).wrapping_add(19728_i64)), 1_i64);
            let _ = (((l.v773 as i64).wrapping_add(19569_i64)), 0_i64);
            return Some(if (((l.v1290 as i64).wrapping_sub(1_i64)) > -3_i64) { 3534 } else { 3536 });
        }
        3534 => {
            return Some(3539);
        }
        3535 => {
            return Some(3536);
        }
        3536 => {
            return Some(3550);
        }
        3537 => {
            return Some(if (((l.v1290 as i64).wrapping_sub(1_i64)) > -3_i64) { 3538 } else { 3549 });
        }
        3538 => {
            return Some(3539);
        }
        3539 => {
            l.v1081 = ((l.size.wrapping_add(0_i64)) as u64);
            l.v1082 = l.v1269;
            return Some(if ((l.size.wrapping_add(0_i64)) == 0_i64) { 3540 } else { 3542 });
        }
        3540 => {
            return None;
        }
        3541 => {
            return Some(3542);
        }
        3542 => {
            return Some(3543);
        }
        3543 => {
            l.v1083 = (l.v1082.wrapping_add(1_i64));
            return Some(3544);
        }
        3544 => {
            return Some(if ((l.v1083.wrapping_sub(1_i64)) != 0_i64) { 3545 } else { 3546 });
        }
        3545 => {
            let _ = free(&[0_i64]);
            return Some(3546);
        }
        3546 => {
            l.v1083 = (l.v1083 as i64).wrapping_add(3_i64);
            l.v1081 = (l.v1081 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v1081 as i64) != 0_i64) { 3544 } else { 3547 });
        }
        3547 => {
            l.v54 = l.v1082;
            return Some(507);
        }
        3548 => {
            return Some(3549);
        }
        3549 => {
            return Some(3550);
        }
        3550 => {
            let _ = free(&[0_i64]);
            l.v1081 = ((l.size.wrapping_add(0_i64)) as u64);
            l.v1082 = l.v1269;
            return Some(if ((l.size.wrapping_add(0_i64)) == 0_i64) { 3551 } else { 3553 });
        }
        3551 => {
            return None;
        }
        3552 => {
            return Some(3553);
        }
        3553 => {
            return Some(3543);
        }
        3554 => {
            return Some(3555);
        }
        3555 => {
            return Some(if ((l.v1021 as i64) == ((3.0_f64).to_bits() as i64)) { 3556 } else { 3565 });
        }
        3556 => {
            return Some(if (((l.v773 as i64).wrapping_add(42672_i64)) == 1_i64) { 3557 } else { 3564 });
        }
        3557 => {
            l.v1023 = ((l.v773 as i64).wrapping_add(42656_i64));
            l.v1024 = (4616_i64.wrapping_mul(((l.v773 as i64).wrapping_add(42664_i64))));
            return Some(3558);
        }
        3558 => {
            return Some(if (l.v1024 != 0_i64) { 3559 } else { 3563 });
        }
        3559 => {
            l.v1024 = (l.v1024 as i64).wrapping_sub(4616_i64);
            l.v120 = ((if ((l.v1023.wrapping_add(4528_i64)) == ((l.v773 as i64).wrapping_add(42676_i64))) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v1023 = (l.v1023 as i64).wrapping_add(4616_i64);
            return Some(if ((l.v120 as i64) != 0_i64) { 3560 } else { 3562 });
        }
        _ => None,
    }
}

// split-helper 90/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=3560..3600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part89(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a05bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b05990 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9107 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef5040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        3560 => {
            return Some(3328);
        }
        3561 => {
            return Some(3562);
        }
        3562 => {
            return Some(3558);
        }
        3563 => {
            return Some(3564);
        }
        3564 => {
            let _ = sub_b05990(&[(0_i64.wrapping_add(43712_i64)), 0_i64]);
            return Some(3565);
        }
        3565 => {
            return Some(3328);
        }
        3566 => {
            return Some(3567);
        }
        3567 => {
            return Some(3568);
        }
        3568 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(3569);
        }
        3569 => {
            return Some(3570);
        }
        3570 => {
            l.v1222 = (0_i64 as f64);
            l.v773 = (((l.v1275 as i64).wrapping_add(0_i64)) as u64);
            return Some(3571);
        }
        3571 => {
            l.v774 = (0_i64 as f64);
            l.v775 = (0_i64 as f64);
            return Some(2543);
        }
        3572 => {
            return Some(3573);
        }
        3573 => {
            return Some(3574);
        }
        3574 => {
            let _ = (l.s2, ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(3575);
        }
        3575 => {
            return Some(3576);
        }
        3576 => {
            let _ = (l.s2, ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(3577);
        }
        3577 => {
            return Some(3578);
        }
        3578 => {
            l.v410 = (0_i64 as i8);
            return Some(1553);
        }
        3579 => {
            return Some(3580);
        }
        3580 => {
            return Some(3581);
        }
        3581 => {
            return Some(if ((l.v445 as i64) < 3_i64) { 3582 } else { 3584 });
        }
        3582 => {
            return Some(1438);
        }
        3583 => {
            return Some(3584);
        }
        3584 => {
            return Some(if ((l.v445 as i64) == 5_i64) { 3585 } else { 3587 });
        }
        3585 => {
            return Some(1438);
        }
        3586 => {
            return Some(3587);
        }
        3587 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            let _ = (((l.v391 as i64).wrapping_add(0_i64)), sub_a05bb0(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v11.wrapping_add(16_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v11.wrapping_add(24_i64))]); 0_i64 }), (0_i64.wrapping_add(0_i64))]));
            return Some(if ((0_i64.wrapping_add(0_i64)) == 5_i64) { 3588 } else { 3590 });
        }
        3588 => {
            return Some(1438);
        }
        3589 => {
            return Some(3590);
        }
        3590 => {
            return Some(3591);
        }
        3591 => {
            l.v391 = (0_i64 as i128);
            l.v1287 = (0_i64 as i128);
            return Some(3578);
        }
        3592 => {
            return Some(3593);
        }
        3593 => {
            l.v389 = (sub_ea9107(&[0_i64, 0_i64]) as i32);
            let _ = sub_ef5040(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(3598);
        }
        3594 => {
            return Some(if ((((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)) != 9_i64) || (bcmp(&[((0_i64.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64, 0_i64]) != 0_i64)) { 3595 } else { 3597 });
        }
        3595 => {
            return Some(1133);
        }
        3596 => {
            return Some(3597);
        }
        3597 => {
            l.v104 = (sub_ea9107(&[0_i64, 0_i64]) as i32);
            let _ = sub_ef5040(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(3598);
        }
        3598 => {
            let _ = ((((l.v1275 as i64).wrapping_add(0_i64)).wrapping_add(25320_i64)), 0_i64);
            return Some(1133);
        }
        3599 => {
            return Some(3600);
        }
        _ => None,
    }
}

// split-helper 91/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=3600..3640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part90(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a6470 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b765a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        3600 => {
            let _ = sub_b765a0(&[0_i64, (0_i64.wrapping_add(8_i64))]);
            let _ = sub_5a6470(&[0_i64, 0_i64]);
            return None;
        }
        3601 => {
            return Some(3602);
        }
        3602 => {
            l.v9 = (l.a3.wrapping_add(8_i64));
            let _ = sub_b765a0(&[0_i64, (0_i64.wrapping_add(84336_i64))]);
            l.v23 = (l.v11.wrapping_add(8_i64));
            l.v24 = (5_i64 as u64);
            return Some(if ((l.v23 ^ -9223372036854775808_i64) < 10_i64) { 3603 } else { 3604 });
        }
        3603 => {
            l.v24 = ((l.v23 ^ -9223372036854775808_i64) as u64);
            return Some(3604);
        }
        3604 => {
            return Some(match (l.v24 as i64) {
                0_i64 => 3606, /* unrecovered variant at 0x863ca0 */
                _ => 3649, /* unrecovered default arm at 0x863ca0 */
            });
        }
        3605 => {
            return Some(3606);
        }
        3606 => {
            return Some(3620);
        }
        3607 => {
            return Some(3608);
        }
        3608 => {
            return Some(if ((l.v11.wrapping_add(16_i64)) == 0_i64) { 3609 } else { 3611 });
        }
        3609 => {
            return Some(3620);
        }
        3610 => {
            return Some(3611);
        }
        3611 => {
            return Some(3650);
        }
        3612 => {
            return Some(3613);
        }
        3613 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v186 = ((l.v11.wrapping_add(24_i64)) as u64);
            return Some(if ((l.v11.wrapping_add(16_i64)) != 0_i64) { 3614 } else { 3615 });
        }
        3614 => {
            l.v188 = ((l.v186 as i64) as f64);
            return Some(3616);
        }
        3615 => {
            l.v187 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v186 as i64), 0_i64]), 0_i64]) as i128);
            l.v188 = (((_mm_unpackhi_pd(&[(l.v187 as i64), (l.v187 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v187 as i64).wrapping_add(0_i64)))) as f64);
            return Some(3616);
        }
        3616 => {
            return Some(if ((l.v188 as i64) != ((0.0_f64).to_bits() as i64)) { 3617 } else { 3619 });
        }
        3617 => {
            return Some(3650);
        }
        3618 => {
            return Some(3619);
        }
        3619 => {
            return Some(3620);
        }
        3620 => {
            l.v6 = ((l.v1275 as i64).wrapping_add(0_i64));
            l.v8 = (((l.v1275 as i64).wrapping_add(0_i64)).wrapping_add(57416_i64));
            let _ = ((((l.v1275 as i64).wrapping_add(0_i64)).wrapping_add(57416_i64)), 0_i64);
            l.v257 = (0_i64 as i8);
            return Some(3671);
        }
        3621 => {
            return Some(3622);
        }
        3622 => {
            l.v192 = ((l.v11.wrapping_add(16_i64)) as f32);
            return Some(if ((l.v192 as i64) != ((0.0_f64).to_bits() as i64)) { 3623 } else { 3625 });
        }
        3623 => {
            return Some(3650);
        }
        3624 => {
            return Some(3625);
        }
        3625 => {
            l.v6 = ((l.v1275 as i64).wrapping_add(0_i64));
            l.v8 = (((l.v1275 as i64).wrapping_add(0_i64)).wrapping_add(57416_i64));
            let _ = ((((l.v1275 as i64).wrapping_add(0_i64)).wrapping_add(57416_i64)), 0_i64);
            return Some(3626);
        }
        3626 => {
            return Some(if ((l.v192 as i64) != ((0.0_f64).to_bits() as i64)) { 3627 } else { 3629 });
        }
        3627 => {
            return Some(3639);
        }
        3628 => {
            return Some(3629);
        }
        3629 => {
            return Some(3637);
        }
        3630 => {
            return Some(3631);
        }
        3631 => {
            l.v185 = ((l.v11.wrapping_add(16_i64)) as f64);
            return Some(if ((l.v185 as i64) != ((0.0_f64).to_bits() as i64)) { 3632 } else { 3634 });
        }
        3632 => {
            return Some(3650);
        }
        3633 => {
            return Some(3634);
        }
        3634 => {
            l.v6 = ((l.v1275 as i64).wrapping_add(0_i64));
            l.v8 = (((l.v1275 as i64).wrapping_add(0_i64)).wrapping_add(57416_i64));
            let _ = ((((l.v1275 as i64).wrapping_add(0_i64)).wrapping_add(57416_i64)), 0_i64);
            return Some(3635);
        }
        3635 => {
            return Some(if ((l.v185 as i64) == ((0.0_f64).to_bits() as i64)) { 3636 } else { 3638 });
        }
        3636 => {
            return Some(3637);
        }
        3637 => {
            l.v257 = (0_i64 as i8);
            return Some(3640);
        }
        3638 => {
            return Some(3639);
        }
        3639 => {
            l.v257 = (1_i64 as i8);
            return Some(3640);
        }
        _ => None,
    }
}

// split-helper 92/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=3640..3680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part91(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_60a220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_613a90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b765a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_fd6780 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        3640 => {
            return Some(3671);
        }
        3641 => {
            return Some(3642);
        }
        3642 => {
            return Some(if ((l.v9.wrapping_add(((8_i64.wrapping_mul((if (l.v23 == -1_i64) { 1_i64 } else { 0_i64 }))).wrapping_add(16_i64)))) != 0_i64) { 3643 } else { 3645 });
        }
        3643 => {
            return Some(3650);
        }
        3644 => {
            return Some(3645);
        }
        3645 => {
            l.v6 = ((l.v1275 as i64).wrapping_add(0_i64));
            l.v8 = (((l.v1275 as i64).wrapping_add(0_i64)).wrapping_add(57416_i64));
            let _ = ((((l.v1275 as i64).wrapping_add(0_i64)).wrapping_add(57416_i64)), 0_i64);
            return Some(3646);
        }
        3646 => {
            l.v258 = ((if ((l.v9.wrapping_add(((8_i64.wrapping_mul((if (l.v23 == -1_i64) { 1_i64 } else { 0_i64 }))).wrapping_add(16_i64)))) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(3647);
        }
        3647 => {
            l.v257 = ((if (l.v258 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) as i8);
            return Some(3671);
        }
        3648 => {
            return Some(3649);
        }
        3649 => {
            return Some(3650);
        }
        3650 => {
            let _ = sub_b765a0(&[0_i64, (0_i64.wrapping_add(8_i64))]);
            l.v256 = ((if ((((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)) == (l.s2.wrapping_add(16_i64))) && (bcmp(&[((0_i64.wrapping_add(0_i64)).wrapping_add(1_i64)), (0_i64.wrapping_add(8_i64)), ((0_i64.wrapping_add(1_i64)).wrapping_add(0_i64))]) == 0_i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != 0_i64) { 3651 } else { 3652 });
        }
        3651 => {
            let _ = free(&[((0_i64.wrapping_add(0_i64)).wrapping_add(1_i64))]);
            return Some(3652);
        }
        3652 => {
            l.v8 = (((l.v1275 as i64).wrapping_add(0_i64)).wrapping_add(57416_i64));
            let _ = ((((l.v1275 as i64).wrapping_add(0_i64)).wrapping_add(57416_i64)), (l.v256 as i64));
            return Some(match (l.v24 as i64) {
                0_i64 => 3654, /* unrecovered variant at 0x863ca0 */
                _ => 3667, /* unrecovered default arm at 0x863ca0 */
            });
        }
        3653 => {
            return Some(3654);
        }
        3654 => {
            l.v257 = ((l.v11.wrapping_add(16_i64)) as i8);
            l.v6 = ((l.v1275 as i64).wrapping_add(0_i64));
            return Some(3669);
        }
        3655 => {
            return Some(3656);
        }
        3656 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v259 = ((l.v11.wrapping_add(24_i64)) as u64);
            return Some(if ((l.v11.wrapping_add(16_i64)) != 0_i64) { 3657 } else { 3658 });
        }
        3657 => {
            l.v261 = ((l.v259 as i64) as f64);
            return Some(3659);
        }
        3658 => {
            l.v260 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v259 as i64), 0_i64]), 0_i64]) as i128);
            l.v261 = (((_mm_unpackhi_pd(&[(l.v260 as i64), (l.v260 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v260 as i64).wrapping_add(0_i64)))) as f64);
            return Some(3659);
        }
        3659 => {
            l.v6 = ((l.v1275 as i64).wrapping_add(0_i64));
            l.v258 = ((if ((l.v261 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(3647);
        }
        3660 => {
            return Some(3661);
        }
        3661 => {
            l.v192 = ((l.v11.wrapping_add(16_i64)) as f32);
            l.v6 = ((l.v1275 as i64).wrapping_add(0_i64));
            return Some(3626);
        }
        3662 => {
            return Some(3663);
        }
        3663 => {
            l.v185 = ((l.v11.wrapping_add(16_i64)) as f64);
            l.v6 = ((l.v1275 as i64).wrapping_add(0_i64));
            return Some(3635);
        }
        3664 => {
            return Some(3665);
        }
        3665 => {
            l.v6 = ((l.v1275 as i64).wrapping_add(0_i64));
            return Some(3646);
        }
        3666 => {
            return Some(3667);
        }
        3667 => {
            l.v257 = (1_i64 as i8);
            l.v6 = ((l.v1275 as i64).wrapping_add(0_i64));
            return Some(3669);
        }
        3668 => {
            return Some(3669);
        }
        3669 => {
            return Some(3671);
        }
        3670 => {
            return Some(3671);
        }
        3671 => {
            let _ = ((l.v6.wrapping_add(43701_i64)), (l.v257 as i64));
            let _ = sub_613a90(&[0_i64, (0_i64.wrapping_add(8_i64))]);
            let _ = sub_60a220(&[(0_i64.wrapping_add(43328_i64))]);
            let _ = ((l.v6.wrapping_add(43360_i64)), ((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)));
            l.v547 = ((l.ptr.wrapping_add(0_i64)) as i128);
            let _ = ((l.v6.wrapping_add(43344_i64)), (l.ptr.wrapping_add(1_i64)));
            let _ = ((l.v6.wrapping_add(43328_i64)), (l.v547 as i64));
            return Some(if ((sub_fd6780(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v6.wrapping_add(42656_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v6.wrapping_add(42664_i64))]); 0_i64 }), (0_i64.wrapping_add(8_i64))]) & 1_i64) == 0_i64) { 3672 } else { 3674 });
        }
        3672 => {
            return Some(3689);
        }
        3673 => {
            return Some(3674);
        }
        3674 => {
            l.v549 = ((l.v6.wrapping_add(42664_i64)) as u64);
            return Some(if ((l.v548 as i64) >= (l.v549 as i64)) { 3675 } else { 3677 });
        }
        3675 => {
            return Some(3023);
        }
        3676 => {
            return Some(3677);
        }
        3677 => {
            l.v550 = (l.v6.wrapping_add(42656_i64));
            l.v11 = (l.v550.wrapping_add(((4616_i64.wrapping_mul((l.v548 as i64))).wrapping_add(528_i64))));
            return Some(if (l.v11 != 0_i64) { 3678 } else { 3682 });
        }
        3678 => {
            l.v7 = (l.v550.wrapping_add(((4616_i64.wrapping_mul((l.v548 as i64))).wrapping_add(520_i64))));
            l.v551 = malloc(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v550.wrapping_add(((4616_i64.wrapping_mul((l.v548 as i64))).wrapping_add(528_i64))))]); 0_i64 })]);
            return Some(if (l.v551 == 0_i64) { 3679 } else { 3681 });
        }
        3679 => {
            return Some(3027);
        }
        _ => None,
    }
}

// split-helper 93/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=3680..3720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part92(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7c7f40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a06f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a33850 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a53cb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a59070 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a9d000 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        3680 => {
            return Some(3681);
        }
        3681 => {
            l.v552 = l.v551;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(3683);
        }
        3682 => {
            l.v552 = (0_i64.wrapping_add(1_i64));
            return Some(3683);
        }
        3683 => {
            return Some(if (l.v8 != 0_i64) { 3684 } else { 3685 });
        }
        3684 => {
            l.v553 = 0_i64;
            l.v554 = 17_i64;
            l.v555 = 0_i64;
            l.v556 = 0_i64;
            return Some(3686);
        }
        3685 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), l.v552);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v11);
            l.v553 = 0_i64;
            l.v555 = l.ptr;
            l.v554 = 13_i64;
            l.v556 = 1_i64;
            return Some(3686);
        }
        3686 => {
            let _ = sub_a59070(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v557 = ((l.v6.wrapping_add(42544_i64)).wrapping_add(1816_i64));
            let _ = ((l.v1325.wrapping_add(0_i64)), -1_i64);
            let _ = sub_a9d000(&[(0_i64.wrapping_add(26296_i64)), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if (l.v11 != 0_i64) { 3687 } else { 3688 });
        }
        3687 => {
            let _ = free(&[0_i64]);
            return Some(3688);
        }
        3688 => {
            return Some(3689);
        }
        3689 => {
            return Some(if (l.s2 == 0_i64) { 3690 } else { 3692 });
        }
        3690 => {
            return None;
        }
        3691 => {
            return Some(3692);
        }
        3692 => {
            l.v54 = (l.s2.wrapping_add(8_i64));
            return Some(507);
        }
        3693 => {
            return Some(3694);
        }
        3694 => {
            l.v11 = (l.a3.wrapping_add(48_i64));
            let _ = sub_7c7f40(&[0_i64, (0_i64.wrapping_add(8_i64))]);
            let _ = sub_7c7f40(&[0_i64, 0_i64]);
            let _ = sub_a06f70(&[0_i64, 0_i64]);
            l.v9 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64));
            l.v70 = (sub_a33850(&[((0_i64.wrapping_add(0_i64)).wrapping_add(1_i64)), ((0_i64.wrapping_add(1_i64)).wrapping_add(0_i64))]) as f64);
            let _ = sub_a53cb0(&[0_i64, 0_i64, 0_i64]);
            l.v71 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64));
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != 0_i64) { 3695 } else { 3696 });
        }
        3695 => {
            let _ = (l.s2, 1_i64);
            l.v72 = l.v1278;
            return Some(3697);
        }
        3696 => {
            l.v72 = l.s2;
            l.v71 = 0_i64;
            return Some(3697);
        }
        3697 => {
            let _ = (l.v72, l.v71);
            return Some(if ((l.s2 != 0_i64) && ((l.v1278.wrapping_add(0_i64)) != 0_i64)) { 3698 } else { 3699 });
        }
        3698 => {
            let _ = free(&[0_i64]);
            return Some(3699);
        }
        3699 => {
            l.v91 = ((l.v12.wrapping_add(23824_i64)) as i8);
            return Some(if ((l.v91 as i64) == -1_i64) { 3700 } else { 3702 });
        }
        3700 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 2_i64);
            let _ = ((l.ptr.wrapping_add(8_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 2_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = (((0_i64.wrapping_add(2_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = (((0_i64.wrapping_add(6_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(15_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.ptr.wrapping_add(1_i64)));
            return Some(3735);
        }
        3701 => {
            return Some(3702);
        }
        3702 => {
            return Some(if ((l.v91 as i64) != 5_i64) { 3703 } else { 3705 });
        }
        3703 => {
            return Some(3733);
        }
        3704 => {
            return Some(3705);
        }
        3705 => {
            l.v92 = ((((l.v1275 as i64).wrapping_add(0_i64)).wrapping_add(23832_i64)) as u64);
            return Some(if ((l.v92 as i64) == 0_i64) { 3706 } else { 3708 });
        }
        3706 => {
            return Some(3733);
        }
        3707 => {
            return Some(3708);
        }
        3708 => {
            let _ = (((l.v1276 as i64).wrapping_add(0_i64)), (((l.v1275 as i64).wrapping_add(0_i64)).wrapping_add(23840_i64)));
            l.v7 = 0_i64;
            l.v8 = 0_i64;
            return Some(3709);
        }
        3709 => {
            l.v93 = ((l.v92 as i64).wrapping_add(360_i64));
            let _ = ((l.size.wrapping_add(0_i64)), (l.v92 as i64));
            l.v1269 = ((l.v92 as i64).wrapping_add(626_i64));
            l.v94 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v1269))));
            l.v95 = -1_i64;
            return Some(3713);
        }
        3710 => {
            return Some(3711);
        }
        3711 => {
            return None;
        }
        3712 => {
            return Some(3713);
        }
        3713 => {
            return Some(3714);
        }
        3714 => {
            return Some(if (l.v94 == 0_i64) { 3715 } else { 3721 });
        }
        3715 => {
            l.v95 = l.v1269;
            return Some(3716);
        }
        3716 => {
            return Some(if (((l.v1276 as i64).wrapping_add(0_i64)) != 0_i64) { 3717 } else { 3719 });
        }
        3717 => {
            let _ = ((((l.v1276 as i64).wrapping_add(0_i64)).wrapping_neg()).wrapping_neg());
            l.v92 = (((l.size.wrapping_add(0_i64)).wrapping_add(((8_i64.wrapping_mul(l.v95)).wrapping_add(632_i64)))) as u64);
            return Some(3709);
        }
        3718 => {
            return Some(3719);
        }
        3719 => {
            return Some(3733);
        }
        _ => None,
    }
}

// split-helper 94/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=3720..3760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part93(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ced4cc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaf5da = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        3720 => {
            return Some(3721);
        }
        3721 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v9 = (l.v93.wrapping_add(24_i64));
            l.v96 = ((l.v93.wrapping_add(16_i64)) as u64);
            l.v97 = (((l.v96 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v96 as i64) >= 4_i64) { 3722 } else { 3723 });
        }
        3722 => {
            l.v96 = (4_i64 as u64);
            return Some(3723);
        }
        3723 => {
            l.v11 = ((l.v97 as i64).wrapping_neg());
            l.v98 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v93.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v98 as i64) != 0_i64) { 3724 } else { 3725 });
        }
        3724 => {
            l.v11 = (l.v98 as i64);
            return Some(3725);
        }
        3725 => {
            l.v99 = (((if (l.v11 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v11 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v95 = (l.v95 as i64).wrapping_add(1_i64) as i64;
            l.v94 = (l.v94 as i64).wrapping_sub(24_i64);
            l.v93 = l.v9;
            return Some(if ((l.v99 as i64) == 1_i64) { 3714 } else { 3726 });
        }
        3726 => {
            return Some(if ((l.v99 as i64) != 0_i64) { 3727 } else { 3729 });
        }
        3727 => {
            return Some(3716);
        }
        3728 => {
            return Some(3729);
        }
        3729 => {
            let _ = sub_ced4cc(&[0_i64, ((0_i64.wrapping_mul(l.v95)).wrapping_add((l.size.wrapping_add(0_i64))))]);
            l.v6 = (l.s2.wrapping_add(0_i64));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            return Some(if ((l.s2.wrapping_add(0_i64)) != 255_i64) { 3730 } else { 3732 });
        }
        3730 => {
            let _ = qmemcpy(&[l.v1278, (l.s2.wrapping_add(1_i64)), 31_i64]);
            let _ = sub_cd6a26(&[0_i64]);
            return Some(3734);
        }
        3731 => {
            return Some(3732);
        }
        3732 => {
            return Some(3733);
        }
        3733 => {
            let _ = qmemcpy(&[l.v1278, ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 31_i64]);
            l.v6 = 0_i64;
            return Some(3734);
        }
        3734 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 2_i64);
            let _ = ((l.ptr.wrapping_add(8_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v6);
            let _ = qmemcpy(&[(0_i64.wrapping_add(1_i64)), l.v1278, 31_i64]);
            return Some(3735);
        }
        3735 => {
            let _ = (((l.v1292 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v1293 as i64), 0_i64);
            l.v105 = malloc(&[0_i64]);
            return Some(if (l.v105 == 0_i64) { 3736 } else { 3738 });
        }
        3736 => {
            return Some(2103);
        }
        3737 => {
            return Some(3738);
        }
        3738 => {
            l.v9 = l.v105;
            let _ = (l.v105, 1835365481_i64);
            l.v106 = malloc(&[0_i64]);
            return Some(if (l.v106 == 0_i64) { 3739 } else { 3741 });
        }
        3739 => {
            return Some(3256);
        }
        3740 => {
            return Some(3741);
        }
        3741 => {
            let _ = ((l.v106.wrapping_add(4_i64)), 115_i64);
            let _ = (l.v106, 1802401130_i64);
            let _ = ((((l.v1278.wrapping_add(0_i64)) as u8) as i64), 3_i64);
            let _ = ((l.v1278.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v1278.wrapping_add(2_i64)), l.v106);
            let _ = ((l.v1278.wrapping_add(3_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 4_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v9);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 4_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), (l.v1292 as i64));
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = sub_eaf5da(&[0_i64, 0_i64, 0_i64]);
            l.v107 = malloc(&[0_i64]);
            return Some(if (l.v107 == 0_i64) { 3742 } else { 3744 });
        }
        3742 => {
            return Some(3261);
        }
        3743 => {
            return Some(3744);
        }
        3744 => {
            l.v7 = l.v107;
            let _ = (l.v107, 8104636957804424294_i64);
            let _ = ((l.v107.wrapping_add(8_i64)), 101_i64);
            l.v108 = malloc(&[0_i64]);
            return Some(if (l.v108 == 0_i64) { 3745 } else { 3747 });
        }
        3745 => {
            return Some(3237);
        }
        3746 => {
            return Some(3747);
        }
        3747 => {
            let _ = ((l.v108.wrapping_add(2_i64)), 25955_i64);
            let _ = (l.v108, 1920298867_i64);
            let _ = ((((l.v1278.wrapping_add(0_i64)) as u8) as i64), 3_i64);
            let _ = ((l.v1278.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v1278.wrapping_add(2_i64)), l.v108);
            let _ = ((l.v1278.wrapping_add(3_i64)), 0_i64);
            l.v109 = ((l.v1292 as i64).wrapping_add(0_i64));
            return Some(if (((l.v1292 as i64).wrapping_add(0_i64)) != 0_i64) { 3748 } else { 3777 });
        }
        3748 => {
            let _ = (((l.v1276 as i64).wrapping_add(0_i64)), ((l.v1292 as i64).wrapping_add(1_i64)));
            l.v11 = 0_i64;
            return Some(3749);
        }
        3749 => {
            return Some(if (2_i64 != 0_i64) { 3750 } else { 3776 });
        }
        3750 => {
            l.v110 = (l.v109.wrapping_add(360_i64));
            let _ = ((l.size.wrapping_add(0_i64)), l.v109);
            l.v1269 = (l.v109.wrapping_add(626_i64));
            l.v111 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v1269))));
            l.v8 = -1_i64;
            return Some(3751);
        }
        3751 => {
            return Some(if (l.v111 == 0_i64) { 3752 } else { 3754 });
        }
        3752 => {
            l.v8 = l.v1269;
            return Some(3771);
        }
        3753 => {
            return Some(3754);
        }
        3754 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v9 = (l.v110.wrapping_add(24_i64));
            l.v112 = ((l.v110.wrapping_add(16_i64)) as u64);
            l.v113 = (((l.v112 as i64).wrapping_sub(9_i64)) as u64);
            return Some(if ((l.v112 as i64) >= 9_i64) { 3755 } else { 3756 });
        }
        3755 => {
            l.v112 = (9_i64 as u64);
            return Some(3756);
        }
        3756 => {
            l.v6 = ((l.v113 as i64).wrapping_neg());
            l.v114 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v110.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v114 as i64) != 0_i64) { 3757 } else { 3758 });
        }
        3757 => {
            l.v6 = (l.v114 as i64);
            return Some(3758);
        }
        3758 => {
            l.v115 = (((if (l.v6 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v6 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v8 = (l.v8 as i64).wrapping_add(1_i64) as i64;
            l.v111 = (l.v111 as i64).wrapping_sub(24_i64);
            l.v110 = l.v9;
            return Some(if ((l.v115 as i64) == 1_i64) { 3751 } else { 3759 });
        }
        3759 => {
            return Some(if ((l.v115 as i64) == 0_i64) { 3760 } else { 3770 });
        }
        _ => None,
    }
}

// split-helper 95/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=3760..3800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part94(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a53 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab653 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaf5da = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        3760 => {
            l.v6 = (l.size.wrapping_add(0_i64));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), (l.size.wrapping_add(0_i64)));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), ((l.v1276 as i64).wrapping_add(0_i64)));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v8);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), (l.v1292 as i64));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            l.v8 = (l.v8 as i64).wrapping_mul(32_i64);
            l.v116 = ((l.v6.wrapping_add(l.v8)) as i128);
            let _ = ((l.s2.wrapping_add(16_i64)), (l.v6.wrapping_add((l.v8.wrapping_add(16_i64)))));
            let _ = (l.s2, (l.v116 as i64));
            let _ = qmemcpy(&[(l.v6.wrapping_add(l.v8)), l.v1278, 32_i64]);
            return Some(if (((l.s2.wrapping_add(0_i64)) != 255_i64) && ((l.s2.wrapping_add(0_i64)) >= 3_i64)) { 3761 } else { 3768 });
        }
        3761 => {
            return Some(if ((l.s2.wrapping_add(0_i64)) == 3_i64) { 3762 } else { 3763 });
        }
        3762 => {
            let _ = sub_3f795d(&[(0_i64.wrapping_add(8_i64)), (0_i64.wrapping_add(16_i64))]);
            return Some(3767);
        }
        3763 => {
            return Some(if ((l.s2.wrapping_add(0_i64)) == 4_i64) { 3764 } else { 3765 });
        }
        3764 => {
            let _ = sub_cd6a53(&[(0_i64.wrapping_add(8_i64))]);
            return Some(3766);
        }
        3765 => {
            let _ = sub_eab653(&[(0_i64.wrapping_add(8_i64))]);
            return Some(3766);
        }
        3766 => {
            return Some(3767);
        }
        3767 => {
            return Some(3768);
        }
        3768 => {
            return Some(3779);
        }
        3769 => {
            return Some(3770);
        }
        3770 => {
            return Some(3771);
        }
        3771 => {
            return Some(if (((l.v1276 as i64).wrapping_add(0_i64)) != 0_i64) { 3772 } else { 3774 });
        }
        3772 => {
            let _ = ((((l.v1276 as i64).wrapping_add(0_i64)).wrapping_neg()).wrapping_neg());
            l.v109 = ((l.size.wrapping_add(0_i64)).wrapping_add(((8_i64.wrapping_mul(l.v8)).wrapping_add(632_i64))));
            return Some(3749);
        }
        3773 => {
            return Some(3774);
        }
        3774 => {
            return Some(3776);
        }
        3775 => {
            return Some(3749);
        }
        3776 => {
            let _ = ((l.ptr.wrapping_add(2_i64)), (l.size.wrapping_add(0_i64)));
            let _ = (((l.ptr.wrapping_add(3_i64)).wrapping_add(0_i64)), l.v8);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 9_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v7);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 9_i64);
            l.v117 = 3_i64;
            l.v118 = (l.v1292 as i64);
            return Some(3778);
        }
        3777 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 9_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v7);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 9_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), (l.v1292 as i64));
            l.v117 = 4_i64;
            l.v118 = 0_i64;
            return Some(3778);
        }
        3778 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(l.v117)), l.v118);
            let _ = sub_eaf5da(&[0_i64, 0_i64, 0_i64]);
            return Some(3779);
        }
        3779 => {
            l.v119 = malloc(&[0_i64]);
            return Some(if (l.v119 == 0_i64) { 3780 } else { 3782 });
        }
        3780 => {
            return Some(3237);
        }
        3781 => {
            return Some(3782);
        }
        3782 => {
            l.v7 = l.v119;
            let _ = ((l.v119.wrapping_add(2_i64)), 29806_i64);
            let _ = (l.v119, 1970236769_i64);
            l.v8 = (l.n.wrapping_add(0_i64));
            l.v120 = ((if ((l.n.wrapping_add(0_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (((l.n.wrapping_add(0_i64)) & -9223372036854775808_i64) == 0_i64) { 3783 } else { 3785 });
        }
        3783 => {
            return Some(3788);
        }
        3784 => {
            return Some(3785);
        }
        3785 => {
            l.v11 = 0_i64;
            return Some(3786);
        }
        3786 => {
            return Some(if true { 3787 } else { 3795 });
        }
        3787 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(3788);
        }
        3788 => {
            return Some(if ((l.v120 as i64) != 0_i64) { 3789 } else { 3791 });
        }
        3789 => {
            return Some(3795);
        }
        3790 => {
            return Some(3791);
        }
        3791 => {
            l.v9 = (l.src.wrapping_add(1_i64));
            l.v11 = 1_i64;
            l.v121 = sub_308640(&[0_i64, 0_i64]);
            return Some(if (l.v121 != 0_i64) { 3792 } else { 3794 });
        }
        3792 => {
            l.v122 = l.v121;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(3796);
        }
        3793 => {
            return Some(3794);
        }
        3794 => {
            return Some(3786);
        }
        3795 => {
            l.v122 = (0_i64.wrapping_add(1_i64));
            l.v8 = 0_i64;
            return Some(3796);
        }
        3796 => {
            let _ = ((((l.v1278.wrapping_add(0_i64)) as u8) as i64), 3_i64);
            let _ = ((l.v1278.wrapping_add(1_i64)), l.v8);
            let _ = ((l.v1278.wrapping_add(2_i64)), l.v122);
            let _ = ((l.v1278.wrapping_add(3_i64)), l.v8);
            l.v123 = ((l.v1292 as i64).wrapping_add(0_i64));
            return Some(if (((l.v1292 as i64).wrapping_add(0_i64)) != 0_i64) { 3797 } else { 3826 });
        }
        3797 => {
            let _ = ((l.size.wrapping_add(0_i64)), ((l.v1292 as i64).wrapping_add(1_i64)));
            return Some(3798);
        }
        3798 => {
            return Some(if (2_i64 != 0_i64) { 3799 } else { 3825 });
        }
        3799 => {
            l.v124 = (l.v123.wrapping_add(360_i64));
            let _ = (((l.v1276 as i64).wrapping_add(0_i64)), l.v123);
            l.v1269 = (l.v123.wrapping_add(626_i64));
            l.v8 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v1269))));
            l.v9 = -1_i64;
            return Some(3800);
        }
        _ => None,
    }
}

// split-helper 96/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=3800..3840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part95(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a53 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab653 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaf5da = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        3800 => {
            return Some(if (l.v8 == 0_i64) { 3801 } else { 3803 });
        }
        3801 => {
            l.v9 = l.v1269;
            return Some(3820);
        }
        3802 => {
            return Some(3803);
        }
        3803 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v11 = (l.v124.wrapping_add(24_i64));
            l.v125 = ((l.v124.wrapping_add(16_i64)) as u64);
            l.v126 = (((l.v125 as i64).wrapping_sub(6_i64)) as u64);
            return Some(if ((l.v125 as i64) >= 6_i64) { 3804 } else { 3805 });
        }
        3804 => {
            l.v125 = (6_i64 as u64);
            return Some(3805);
        }
        3805 => {
            l.v6 = ((l.v126 as i64).wrapping_neg());
            l.v127 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v124.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v127 as i64) != 0_i64) { 3806 } else { 3807 });
        }
        3806 => {
            l.v6 = (l.v127 as i64);
            return Some(3807);
        }
        3807 => {
            l.v128 = (((if (l.v6 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v6 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v9 = (l.v9 as i64).wrapping_add(1_i64) as i64;
            l.v8 = (l.v8 as i64).wrapping_sub(24_i64);
            l.v124 = l.v11;
            return Some(if ((l.v128 as i64) == 1_i64) { 3800 } else { 3808 });
        }
        3808 => {
            return Some(if ((l.v128 as i64) == 0_i64) { 3809 } else { 3819 });
        }
        3809 => {
            l.v6 = ((l.v1276 as i64).wrapping_add(0_i64));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), ((l.v1276 as i64).wrapping_add(0_i64)));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), (l.size.wrapping_add(0_i64)));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v9);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), (l.v1292 as i64));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            l.v9 = (l.v9 as i64).wrapping_mul(32_i64);
            l.v129 = ((l.v6.wrapping_add(l.v9)) as i128);
            let _ = ((l.s2.wrapping_add(16_i64)), (l.v6.wrapping_add((l.v9.wrapping_add(16_i64)))));
            let _ = (l.s2, (l.v129 as i64));
            let _ = qmemcpy(&[(l.v6.wrapping_add(l.v9)), l.v1278, 32_i64]);
            return Some(if (((l.s2.wrapping_add(0_i64)) != 255_i64) && ((l.s2.wrapping_add(0_i64)) >= 3_i64)) { 3810 } else { 3817 });
        }
        3810 => {
            return Some(if ((l.s2.wrapping_add(0_i64)) == 3_i64) { 3811 } else { 3812 });
        }
        3811 => {
            let _ = sub_3f795d(&[(0_i64.wrapping_add(8_i64)), (0_i64.wrapping_add(16_i64))]);
            return Some(3816);
        }
        3812 => {
            return Some(if ((l.s2.wrapping_add(0_i64)) == 4_i64) { 3813 } else { 3814 });
        }
        3813 => {
            let _ = sub_cd6a53(&[(0_i64.wrapping_add(8_i64))]);
            return Some(3815);
        }
        3814 => {
            let _ = sub_eab653(&[(0_i64.wrapping_add(8_i64))]);
            return Some(3815);
        }
        3815 => {
            return Some(3816);
        }
        3816 => {
            return Some(3817);
        }
        3817 => {
            return Some(3828);
        }
        3818 => {
            return Some(3819);
        }
        3819 => {
            return Some(3820);
        }
        3820 => {
            return Some(if ((l.size.wrapping_add(0_i64)) != 0_i64) { 3821 } else { 3823 });
        }
        3821 => {
            let _ = (((l.size.wrapping_add(0_i64)).wrapping_neg()).wrapping_neg());
            l.v123 = (((l.v1276 as i64).wrapping_add(0_i64)).wrapping_add(((8_i64.wrapping_mul(l.v9)).wrapping_add(632_i64))));
            return Some(3798);
        }
        3822 => {
            return Some(3823);
        }
        3823 => {
            return Some(3825);
        }
        3824 => {
            return Some(3798);
        }
        3825 => {
            let _ = ((l.ptr.wrapping_add(2_i64)), ((l.v1276 as i64).wrapping_add(0_i64)));
            let _ = (((l.ptr.wrapping_add(3_i64)).wrapping_add(0_i64)), l.v9);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v7);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 6_i64);
            l.v131 = (l.v1292 as i64);
            l.v130 = 3_i64;
            return Some(3827);
        }
        3826 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v7);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), (l.v1292 as i64));
            l.v130 = 4_i64;
            l.v131 = 0_i64;
            return Some(3827);
        }
        3827 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(l.v130)), l.v131);
            let _ = sub_eaf5da(&[0_i64, 0_i64, 0_i64]);
            return Some(3828);
        }
        3828 => {
            l.v132 = malloc(&[0_i64]);
            return Some(if (l.v132 == 0_i64) { 3829 } else { 3831 });
        }
        3829 => {
            return Some(3263);
        }
        3830 => {
            return Some(3831);
        }
        3831 => {
            l.v7 = l.v132;
            let _ = qmemcpy(&[l.v132, ("item_context".as_ptr() as i64), 12_i64]);
            l.v133 = malloc(&[0_i64]);
            return Some(if (l.v133 == 0_i64) { 3832 } else { 3834 });
        }
        3832 => {
            return Some(3263);
        }
        3833 => {
            return Some(3834);
        }
        3834 => {
            let _ = qmemcpy(&[l.v133, ("map_rotation".as_ptr() as i64), 12_i64]);
            let _ = ((((l.v1278.wrapping_add(0_i64)) as u8) as i64), 3_i64);
            let _ = ((l.v1278.wrapping_add(1_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = ((l.v1278.wrapping_add(2_i64)), l.v133);
            let _ = ((l.v1278.wrapping_add(3_i64)), (0_i64.wrapping_add(3_i64)));
            l.v134 = ((l.v1292 as i64).wrapping_add(0_i64));
            return Some(if (((l.v1292 as i64).wrapping_add(0_i64)) != 0_i64) { 3835 } else { 3864 });
        }
        3835 => {
            let _ = (((l.v1276 as i64).wrapping_add(0_i64)), ((l.v1292 as i64).wrapping_add(1_i64)));
            return Some(3836);
        }
        3836 => {
            return Some(if (2_i64 != 0_i64) { 3837 } else { 3863 });
        }
        3837 => {
            l.v135 = (l.v134.wrapping_add(360_i64));
            let _ = ((l.size.wrapping_add(0_i64)), l.v134);
            l.v1269 = (l.v134.wrapping_add(626_i64));
            l.v8 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v1269))));
            l.v9 = -1_i64;
            return Some(3838);
        }
        3838 => {
            return Some(if (l.v8 == 0_i64) { 3839 } else { 3841 });
        }
        3839 => {
            l.v9 = l.v1269;
            return Some(3858);
        }
        _ => None,
    }
}

// split-helper 97/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=3840..3880
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part96(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a53 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab653 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaf5da = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ed176d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        3840 => {
            return Some(3841);
        }
        3841 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v11 = (l.v135.wrapping_add(24_i64));
            l.v136 = ((l.v135.wrapping_add(16_i64)) as u64);
            l.v137 = (((l.v136 as i64).wrapping_sub(12_i64)) as u64);
            return Some(if ((l.v136 as i64) >= 12_i64) { 3842 } else { 3843 });
        }
        3842 => {
            l.v136 = (12_i64 as u64);
            return Some(3843);
        }
        3843 => {
            l.v138 = ((l.v137 as i64).wrapping_neg());
            l.v139 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v135.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v139 as i64) != 0_i64) { 3844 } else { 3845 });
        }
        3844 => {
            l.v138 = (l.v139 as i64);
            return Some(3845);
        }
        3845 => {
            l.v140 = (((if (l.v138 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v138 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v9 = (l.v9 as i64).wrapping_add(1_i64) as i64;
            l.v8 = (l.v8 as i64).wrapping_sub(24_i64);
            l.v135 = l.v11;
            return Some(if ((l.v140 as i64) == 1_i64) { 3838 } else { 3846 });
        }
        3846 => {
            return Some(if ((l.v140 as i64) == 0_i64) { 3847 } else { 3857 });
        }
        3847 => {
            l.v141 = ((l.size.wrapping_add(0_i64)) as u64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), (l.size.wrapping_add(0_i64)));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), ((l.v1276 as i64).wrapping_add(0_i64)));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v9);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), (l.v1292 as i64));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            l.v9 = (l.v9 as i64).wrapping_mul(32_i64);
            l.v142 = (((l.v141 as i64).wrapping_add(l.v9)) as i128);
            let _ = ((l.s2.wrapping_add(16_i64)), ((l.v141 as i64).wrapping_add((l.v9.wrapping_add(16_i64)))));
            let _ = (l.s2, (l.v142 as i64));
            let _ = qmemcpy(&[((l.v141 as i64).wrapping_add(l.v9)), l.v1278, 32_i64]);
            return Some(if (((l.s2.wrapping_add(0_i64)) != 255_i64) && ((l.s2.wrapping_add(0_i64)) >= 3_i64)) { 3848 } else { 3855 });
        }
        3848 => {
            return Some(if ((l.s2.wrapping_add(0_i64)) == 3_i64) { 3849 } else { 3850 });
        }
        3849 => {
            let _ = sub_3f795d(&[(0_i64.wrapping_add(8_i64)), (0_i64.wrapping_add(16_i64))]);
            return Some(3854);
        }
        3850 => {
            return Some(if ((l.s2.wrapping_add(0_i64)) == 4_i64) { 3851 } else { 3852 });
        }
        3851 => {
            let _ = sub_cd6a53(&[(0_i64.wrapping_add(8_i64))]);
            return Some(3853);
        }
        3852 => {
            let _ = sub_eab653(&[(0_i64.wrapping_add(8_i64))]);
            return Some(3853);
        }
        3853 => {
            return Some(3854);
        }
        3854 => {
            return Some(3855);
        }
        3855 => {
            return Some(3866);
        }
        3856 => {
            return Some(3857);
        }
        3857 => {
            return Some(3858);
        }
        3858 => {
            return Some(if (((l.v1276 as i64).wrapping_add(0_i64)) != 0_i64) { 3859 } else { 3861 });
        }
        3859 => {
            let _ = ((((l.v1276 as i64).wrapping_add(0_i64)).wrapping_neg()).wrapping_neg());
            l.v134 = ((l.size.wrapping_add(0_i64)).wrapping_add(((8_i64.wrapping_mul(l.v9)).wrapping_add(632_i64))));
            return Some(3836);
        }
        3860 => {
            return Some(3861);
        }
        3861 => {
            return Some(3863);
        }
        3862 => {
            return Some(3836);
        }
        3863 => {
            let _ = ((l.ptr.wrapping_add(2_i64)), (l.size.wrapping_add(0_i64)));
            let _ = (((l.ptr.wrapping_add(3_i64)).wrapping_add(0_i64)), l.v9);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 12_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v7);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 12_i64);
            l.v144 = (l.v1292 as i64);
            l.v143 = 3_i64;
            return Some(3865);
        }
        3864 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 12_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v7);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 12_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), (l.v1292 as i64));
            l.v143 = 4_i64;
            l.v144 = 0_i64;
            return Some(3865);
        }
        3865 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(l.v143)), l.v144);
            let _ = sub_eaf5da(&[0_i64, 0_i64, 0_i64]);
            return Some(3866);
        }
        3866 => {
            l.v145 = malloc(&[0_i64]);
            return Some(if (l.v145 == 0_i64) { 3867 } else { 3869 });
        }
        3867 => {
            return Some(3237);
        }
        3868 => {
            return Some(3869);
        }
        3869 => {
            l.v146 = l.v145;
            let _ = ((l.v145.wrapping_add(2_i64)), 29797_i64);
            let _ = (l.v145, 1819042167_i64);
            let _ = sub_ed176d(&[0_i64, 0_i64]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 3870 } else { 3871 });
        }
        3870 => {
            let _ = (l.s2, ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)));
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(3871);
        }
        3871 => {
            let _ = qmemcpy(&[l.v1278, l.ptr, 32_i64]);
            l.v147 = ((l.v1292 as i64).wrapping_add(0_i64));
            return Some(if (((l.v1292 as i64).wrapping_add(0_i64)) != 0_i64) { 3872 } else { 3901 });
        }
        3872 => {
            let _ = (((l.v1276 as i64).wrapping_add(0_i64)), ((l.v1292 as i64).wrapping_add(1_i64)));
            return Some(3873);
        }
        3873 => {
            return Some(if (2_i64 != 0_i64) { 3874 } else { 3900 });
        }
        3874 => {
            l.v148 = (l.v147.wrapping_add(360_i64));
            let _ = ((l.size.wrapping_add(0_i64)), l.v147);
            l.v1269 = (l.v147.wrapping_add(626_i64));
            l.v149 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v1269))));
            l.v150 = -1_i64;
            return Some(3875);
        }
        3875 => {
            return Some(if (l.v149 == 0_i64) { 3876 } else { 3878 });
        }
        3876 => {
            l.v150 = l.v1269;
            return Some(3895);
        }
        3877 => {
            return Some(3878);
        }
        3878 => {
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            l.v151 = (l.v148.wrapping_add(24_i64));
            l.v152 = ((l.v148.wrapping_add(16_i64)) as u64);
            l.v153 = (((l.v152 as i64).wrapping_sub(6_i64)) as u64);
            return Some(if ((l.v152 as i64) >= 6_i64) { 3879 } else { 3880 });
        }
        3879 => {
            l.v152 = (6_i64 as u64);
            return Some(3880);
        }
        _ => None,
    }
}

// split-helper 98/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=3880..3920
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part97(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1776f90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a06f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a33850 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a53 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9142 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab653 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaf5da = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        3880 => {
            l.v154 = ((l.v153 as i64).wrapping_neg());
            l.v155 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v148.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v155 as i64) != 0_i64) { 3881 } else { 3882 });
        }
        3881 => {
            l.v154 = (l.v155 as i64);
            return Some(3882);
        }
        3882 => {
            l.v156 = (((if (l.v154 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v154 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v150 = (l.v150 as i64).wrapping_add(1_i64) as i64;
            l.v149 = (l.v149 as i64).wrapping_sub(24_i64);
            l.v148 = l.v151;
            return Some(if ((l.v156 as i64) == 1_i64) { 3875 } else { 3883 });
        }
        3883 => {
            return Some(if ((l.v156 as i64) == 0_i64) { 3884 } else { 3894 });
        }
        3884 => {
            l.v157 = ((l.size.wrapping_add(0_i64)) as u64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), (l.size.wrapping_add(0_i64)));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), ((l.v1276 as i64).wrapping_add(0_i64)));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), l.v150);
            let _ = (((l.ptr.wrapping_add(2_i64)).wrapping_add(0_i64)), (l.v1292 as i64));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = sub_3f795d(&[0_i64, 0_i64]);
            l.v158 = (32_i64.wrapping_mul(l.v150));
            l.v159 = (((l.v157 as i64).wrapping_add(l.v158)) as i128);
            let _ = ((l.s2.wrapping_add(16_i64)), ((l.v157 as i64).wrapping_add((l.v158.wrapping_add(16_i64)))));
            let _ = (l.s2, (l.v159 as i64));
            let _ = qmemcpy(&[((l.v157 as i64).wrapping_add(l.v158)), l.v1278, 32_i64]);
            l.v160 = (((l.v1275 as i64).wrapping_add(0_i64)) as u64);
            return Some(if (((l.s2.wrapping_add(0_i64)) != 255_i64) && ((l.s2.wrapping_add(0_i64)) >= 3_i64)) { 3885 } else { 3892 });
        }
        3885 => {
            return Some(if ((l.s2.wrapping_add(0_i64)) == 3_i64) { 3886 } else { 3887 });
        }
        3886 => {
            let _ = sub_3f795d(&[(0_i64.wrapping_add(8_i64)), (0_i64.wrapping_add(16_i64))]);
            return Some(3891);
        }
        3887 => {
            return Some(if ((l.s2.wrapping_add(0_i64)) == 4_i64) { 3888 } else { 3889 });
        }
        3888 => {
            let _ = sub_cd6a53(&[(0_i64.wrapping_add(8_i64))]);
            return Some(3890);
        }
        3889 => {
            let _ = sub_eab653(&[(0_i64.wrapping_add(8_i64))]);
            return Some(3890);
        }
        3890 => {
            return Some(3891);
        }
        3891 => {
            return Some(3892);
        }
        3892 => {
            return Some(3903);
        }
        3893 => {
            return Some(3894);
        }
        3894 => {
            return Some(3895);
        }
        3895 => {
            return Some(if (((l.v1276 as i64).wrapping_add(0_i64)) != 0_i64) { 3896 } else { 3898 });
        }
        3896 => {
            let _ = ((((l.v1276 as i64).wrapping_add(0_i64)).wrapping_neg()).wrapping_neg());
            l.v147 = ((l.size.wrapping_add(0_i64)).wrapping_add(((8_i64.wrapping_mul(l.v150)).wrapping_add(632_i64))));
            return Some(3873);
        }
        3897 => {
            return Some(3898);
        }
        3898 => {
            return Some(3900);
        }
        3899 => {
            return Some(3873);
        }
        3900 => {
            let _ = ((l.ptr.wrapping_add(2_i64)), (l.size.wrapping_add(0_i64)));
            let _ = (((l.ptr.wrapping_add(3_i64)).wrapping_add(0_i64)), l.v150);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v146);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 6_i64);
            l.v162 = (l.v1292 as i64);
            l.v161 = 3_i64;
            return Some(3902);
        }
        3901 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v146);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 6_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), (l.v1292 as i64));
            l.v161 = 4_i64;
            l.v162 = 0_i64;
            return Some(3902);
        }
        3902 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(l.v161)), l.v162);
            let _ = sub_eaf5da(&[0_i64, 0_i64, 0_i64]);
            l.v160 = (((l.v1275 as i64).wrapping_add(0_i64)) as u64);
            return Some(3903);
        }
        3903 => {
            let _ = ((l.s2.wrapping_add(24_i64)), (l.v1293 as i64));
            let _ = ((l.s2.wrapping_add(8_i64)), _mm_loadu_si128(&[(l.v1292 as i64)]));
            let _ = ((l.s2.wrapping_add(0_i64)), 5_i64);
            l.v163 = ((l.v160 as i64).wrapping_add(25504_i64));
            l.v164 = ((l.v160 as i64).wrapping_add(25512_i64));
            let _ = ((l.ptr.wrapping_add(1_i64)), (l.s2.wrapping_add(16_i64)));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 5_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), (l.s2.wrapping_add(1_i64)));
            let _ = ((((l.ptr.wrapping_add(0_i64)).wrapping_add(2_i64)).wrapping_add(1_i64)), ((l.s2.wrapping_add(8_i64)).wrapping_shr((8_i64 as u32))));
            let _ = ((((l.ptr.wrapping_add(0_i64)).wrapping_add(6_i64)).wrapping_add(1_i64)), ((l.s2.wrapping_add(12_i64)).wrapping_shr((8_i64 as u32))));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(15_i64)), (l.s2.wrapping_add(15_i64)));
            l.v165 = l.ptr;
            let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) });
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) >= 3_i64) { 3904 } else { 3911 });
        }
        3904 => {
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == 3_i64) { 3905 } else { 3906 });
        }
        3905 => {
            let _ = sub_3f795d(&[((0_i64.wrapping_add(0_i64)).wrapping_add(1_i64)), ((0_i64.wrapping_add(1_i64)).wrapping_add(0_i64))]);
            return Some(3910);
        }
        3906 => {
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == 4_i64) { 3907 } else { 3908 });
        }
        3907 => {
            let _ = sub_cd6a53(&[((0_i64.wrapping_add(0_i64)).wrapping_add(1_i64))]);
            return Some(3909);
        }
        3908 => {
            let _ = sub_eab653(&[((0_i64.wrapping_add(0_i64)).wrapping_add(1_i64))]);
            return Some(3909);
        }
        3909 => {
            return Some(3910);
        }
        3910 => {
            return Some(3911);
        }
        3911 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 3912 } else { 3921 });
        }
        3912 => {
            return Some(if (((l.v160 as i64).wrapping_add(23824_i64)) == 5_i64) { 3913 } else { 3920 });
        }
        3913 => {
            let _ = (((l.v237 as i64).wrapping_add(0_i64)), sub_ea9142(&[0_i64, 0_i64, 0_i64]));
            l.v1292 = ((l.v237 as i64) as i128);
            let _ = (((l.v237 as i64).wrapping_add(1_i64)), 1802401130_i64);
            let _ = ((l.v1293 as i64), 4_i64);
            let _ = sub_a06f70(&[0_i64, 0_i64]);
            l.v238 = (l.v1278.wrapping_add(1_i64));
            l.v244 = (sub_a33850(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]) as f64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            return Some(if ((((l.v244 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) { 3914 } else { 3915 });
        }
        3914 => {
            l.v245 = (0_i64 as i8);
            return Some(3916);
        }
        3915 => {
            let _ = ((l.v1275 as i64), (l.v244 as i64));
            let _ = sub_1776f90(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v244 = ((l.v1275 as i64) as f64);
            l.v245 = (2_i64 as i8);
            return Some(3916);
        }
        3916 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), (l.v245 as i64));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 2_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), (l.v244 as i64));
            let _ = sub_eadb57(&[0_i64, (0_i64.wrapping_add(23832_i64)), 0_i64, 0_i64]);
            return Some(if ((l.s2.wrapping_add(0_i64)) != 255_i64) { 3917 } else { 3918 });
        }
        3917 => {
            let _ = sub_cd6a26(&[0_i64]);
            return Some(3918);
        }
        3918 => {
            let _ = sub_3f795d(&[(0_i64.wrapping_add(0_i64)), 0_i64]);
            return Some(3922);
        }
        3919 => {
            return Some(3920);
        }
        _ => None,
    }
}

// split-helper 99/99 | addr=0x863ca0 | source=crates/kr-services/src/ingame.rs:113 | blocks=3920..3939
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_863ca0_part98(l: &mut Locals863CA0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a9d000 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a53 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab653 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        3920 => {
            let _ = ((l.v1316.wrapping_add(0_i64)), -1_i64);
            return Some(3923);
        }
        3921 => {
            return Some(3922);
        }
        3922 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), l.src);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            return Some(3923);
        }
        3923 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) >= 3_i64) { 3924 } else { 3931 });
        }
        3924 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) == 3_i64) { 3925 } else { 3926 });
        }
        3925 => {
            let _ = sub_3f795d(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            return Some(3930);
        }
        3926 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) == 4_i64) { 3927 } else { 3928 });
        }
        3927 => {
            let _ = sub_cd6a53(&[(0_i64.wrapping_add(1_i64))]);
            return Some(3929);
        }
        3928 => {
            let _ = sub_eab653(&[(0_i64.wrapping_add(1_i64))]);
            return Some(3929);
        }
        3929 => {
            return Some(3930);
        }
        3930 => {
            return Some(3931);
        }
        3931 => {
            l.v246 = (l.src.wrapping_add(0_i64));
            return Some(if ((l.src.wrapping_add(0_i64)) != 0_i64) { 3932 } else { 3933 });
        }
        3932 => {
            l.v168 = (l.src.wrapping_add(1_i64));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 1_i64);
            l.v165 = l.s2;
            return Some(3934);
        }
        3933 => {
            l.v246 = 0_i64;
            return Some(3934);
        }
        3934 => {
            let _ = ((l.v165.wrapping_add(0_i64)), l.v246);
            return Some(if ((((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != 0_i64) && (l.s2 != 0_i64)) { 3935 } else { 3936 });
        }
        3935 => {
            let _ = free(&[0_i64]);
            return Some(3936);
        }
        3936 => {
            return Some(if ((l.v1316.wrapping_add(0_i64)) != -1_i64) { 3937 } else { 3938 });
        }
        3937 => {
            l.v247 = (((l.v160 as i64).wrapping_add(42544_i64)).wrapping_add(1816_i64));
            let _ = ((l.v1326.wrapping_add(0_i64)), -1_i64);
            let _ = sub_a9d000(&[(0_i64.wrapping_add(26296_i64)), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(3938);
        }
        3938 => {
            let _ = sub_5946b0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_5946b0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x863ca0 | size=56601B | source=crates/kr-services/src/ingame.rs:113
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_863ca0(mut a1: u64, mut a2: i64, mut a3: i64, mut a4: i128, mut a5: i128, mut a6: i128) {
    let mut l = Locals863CA0 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        i: 0_i32,
        j: 0_i32,
        n: 0_i64,
        ptr: 0_i64,
        s2: 0_i64,
        size: 0_i64,
        src: 0_i64,
        v10: 0_i64,
        v100: 0_u64,
        v1000: 0_i64,
        v1001: 0_i64,
        v1002: 0_i64,
        v1003: 0_i64,
        v1004: 0_i64,
        v1005: 0_i64,
        v1006: 0_i64,
        v1007: 0_i64,
        v1008: 0_i64,
        v1009: 0_i64,
        v101: 0_u64,
        v1010: 0_i64,
        v1011: 0_i64,
        v1012: 0_i64,
        v1013: 0_u64,
        v1014: 0_i64,
        v1015: 0_i64,
        v1016: 0_u64,
        v1017: 0_u64,
        v1018: 0_i64,
        v1019: 0_u64,
        v102: 0_i64,
        v1020: 0_u64,
        v1021: 0.0_f64,
        v1022: 0_i128,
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
        v1032: 0_i128,
        v1033: 0.0_f64,
        v1034: 0_u64,
        v1035: 0.0_f64,
        v1036: 0_u64,
        v1037: 0_i128,
        v1038: 0_i64,
        v1039: 0_i64,
        v104: 0_i32,
        v1040: 0_i32,
        v1041: 0_i64,
        v1042: 0_i64,
        v1043: 0_i64,
        v1044: 0_u64,
        v1045: 0_i8,
        v1046: 0_i8,
        v1047: 0_i64,
        v1048: 0_i64,
        v1049: 0_i64,
        v105: 0_i64,
        v1050: 0_i8,
        v1051: 0_i32,
        v1052: 0_i64,
        v1053: 0_i64,
        v1054: 0_i64,
        v1055: 0_i8,
        v1056: 0.0_f64,
        v1057: 0.0_f64,
        v1058: 0_i64,
        v1059: 0_i64,
        v106: 0_i64,
        v1060: 0_i64,
        v1061: 0_i64,
        v1062: 0_i64,
        v1063: 0_i64,
        v1064: 0_i64,
        v1065: 0_i64,
        v1066: 0_i64,
        v1067: 0_i64,
        v1068: 0_i64,
        v1069: 0_i64,
        v107: 0_i64,
        v1070: 0_i64,
        v1071: 0_i64,
        v1072: 0_i64,
        v1073: 0_i64,
        v1074: 0_i64,
        v1075: 0_i64,
        v1076: 0_i64,
        v1077: 0_i64,
        v1078: 0_i128,
        v1079: 0_i128,
        v108: 0_i64,
        v1080: 0_i128,
        v1081: 0_u64,
        v1082: 0_i64,
        v1083: 0_i64,
        v1084: 0_u64,
        v1085: 0_i128,
        v1086: 0.0_f64,
        v1087: 0_i64,
        v1088: 0_i64,
        v1089: 0.0_f64,
        v109: 0_i64,
        v1090: 0_i64,
        v1091: 0_i128,
        v1092: 0_i128,
        v1093: 0_i128,
        v1094: 0_i64,
        v1095: 0_i128,
        v1096: 0_i64,
        v1097: 0_i64,
        v1098: 0_i64,
        v1099: 0_u64,
        v11: 0_i64,
        v110: 0_i64,
        v1100: 0_i128,
        v1101: 0.0_f64,
        v1102: 0_i64,
        v1103: 0_i64,
        v1104: 0_i64,
        v1105: 0_i128,
        v1106: 0_i64,
        v1107: 0_i64,
        v1108: 0_i64,
        v1109: 0_u64,
        v111: 0_i64,
        v1110: 0.0_f64,
        v1111: 0_i64,
        v1112: 0_u64,
        v1113: 0_u64,
        v1114: 0_i128,
        v1115: 0_i64,
        v1116: 0_i128,
        v1117: 0_i128,
        v1118: 0_i128,
        v1119: 0_i64,
        v112: 0_u64,
        v1120: 0_i64,
        v1121: 0_u64,
        v1122: 0_u64,
        v1123: 0_i32,
        v1124: 0_i8,
        v1125: 0_i32,
        v1126: 0_i64,
        v1127: 0_i64,
        v1128: 0_i128,
        v1129: 0_i128,
        v113: 0_u64,
        v1130: 0_i64,
        v1131: 0_i64,
        v1132: 0_u64,
        v1133: 0_u64,
        v1134: 0_i128,
        v1135: 0.0_f64,
        v1136: 0_u64,
        v1137: 0_u8,
        v1138: 0_i8,
        v1139: 0.0_f64,
        v114: 0_i32,
        v1140: 0_i8,
        v1141: 0_i64,
        v1142: 0_i128,
        v1143: 0_i128,
        v1144: 0_i8,
        v1145: 0_i64,
        v1146: 0_i64,
        v1147: 0_i64,
        v1148: 0.0_f64,
        v1149: 0_i64,
        v115: 0_i8,
        v1150: false,
        v1151: 0_u64,
        v1152: 0.0_f64,
        v1153: 0_i128,
        v1154: 0_i64,
        v1155: 0_i64,
        v1156: 0_i64,
        v1157: 0.0_f32,
        v1158: 0_i64,
        v1159: 0_i64,
        v116: 0_i128,
        v1160: 0.0_f32,
        v1161: 0_u64,
        v1162: 0_i128,
        v1163: 0.0_f64,
        v1164: 0_u32,
        v1165: 0_i64,
        v1166: 0_i64,
        v1167: 0_i64,
        v1169: 0.0_f64,
        v117: 0_i64,
        v1170: 0_i64,
        v1171: 0_u64,
        v1172: 0_i128,
        v1173: 0_i128,
        v1174: 0_i64,
        v1175: 0_i64,
        v1176: 0_i64,
        v1177: 0_i128,
        v1179: 0_i64,
        v118: 0_i64,
        v1180: 0_i32,
        v1181: 0_i64,
        v1182: 0_i64,
        v1183: 0_i64,
        v1185: 0_i64,
        v1186: 0_i64,
        v1187: 0_i64,
        v1188: 0_i64,
        v1189: 0_i64,
        v119: 0_i64,
        v1190: 0_i64,
        v1191: 0_i64,
        v1192: 0_i64,
        v1193: 0_i64,
        v1194: 0_i64,
        v1195: 0_u32,
        v1196: 0_i64,
        v1197: 0_i8,
        v1198: 0_i64,
        v1199: 0_i64,
        v12: 0_i64,
        v120: false,
        v1200: 0_i64,
        v1201: 0_i64,
        v1202: 0_i64,
        v1203: 0_i64,
        v1204: 0_i64,
        v1205: 0_i64,
        v1206: 0_i64,
        v1207: 0_i64,
        v1208: 0_i64,
        v1209: 0_i64,
        v121: 0_i64,
        v1210: 0_i64,
        v1211: 0_i64,
        v1212: 0_i64,
        v1213: 0_i64,
        v1214: 0_i64,
        v1215: 0_i64,
        v1216: 0_i64,
        v1217: 0_i64,
        v1218: 0_i64,
        v1219: 0_i64,
        v122: 0_i64,
        v1220: 0_i64,
        v1221: 0_i64,
        v1222: 0.0_f64,
        v1223: 0_u64,
        v1224: 0.0_f64,
        v1225: 0_i64,
        v1226: 0_i64,
        v1227: 0_i64,
        v1228: 0_i64,
        v1229: 0_i64,
        v123: 0_i64,
        v1230: 0_i64,
        v1231: 0_i64,
        v1232: 0_i64,
        v1233: 0_u8,
        v1234: 0_i64,
        v1235: 0_i64,
        v1236: 0_i64,
        v1237: 0.0_f64,
        v1238: 0_i64,
        v1239: 0_i64,
        v124: 0_i64,
        v1240: 0_i64,
        v1241: 0_i64,
        v1242: 0_i64,
        v1243: 0_i64,
        v1244: 0_i64,
        v1245: 0_i64,
        v1246: 0_i64,
        v1247: 0_i64,
        v1248: 0_i64,
        v1249: 0_i64,
        v125: 0_u64,
        v1250: 0_i64,
        v1251: 0_i64,
        v1252: 0_i64,
        v1253: 0_i64,
        v1254: 0_i64,
        v1255: 0_i64,
        v1256: 0_i64,
        v1257: 0_i64,
        v1258: 0_i64,
        v1259: 0_i64,
        v126: 0_u64,
        v1260: 0_i64,
        v1261: 0_i64,
        v1262: 0_i64,
        v1263: 0.0_f64,
        v1264: 0.0_f64,
        v1266: 0_i128,
        v1267: 0_i128,
        v1268: 0_i64,
        v1269: 0_i64,
        v127: 0_i32,
        v1270: 0_i128,
        v1271: 0_i64,
        v1273: 0_i64,
        v1275: 0_i128,
        v1276: 0_i128,
        v1278: 0_i64,
        v1279: 0_i128,
        v128: 0_i8,
        v1280: 0_i64,
        v1281: 0_i64,
        v1283: 0_i64,
        v1284: 0_i64,
        v1286: 0_i64,
        v1287: 0_i128,
        v1288: 0_i64,
        v1289: 0_i64,
        v129: 0_i128,
        v1290: 0_u64,
        v1291: 0_i64,
        v1292: 0_i128,
        v1293: 0_i128,
        v1294: 0_i64,
        v1295: 0_i64,
        v1296: 0_i32,
        v1297: 0_i128,
        v1299: 0_i64,
        v13: 0_i64,
        v130: 0_i64,
        v1300: 0_i64,
        v1301: 0_i128,
        v1302: 0_i64,
        v1303: 0_i64,
        v1305: 0_i64,
        v1306: 0_u64,
        v131: 0_i64,
        v1312: 0_i64,
        v1313: 0_i128,
        v1314: 0.0_f64,
        v1315: 0_i64,
        v1316: 0_i64,
        v1317: 0_i64,
        v1318: 0_i64,
        v1319: 0_i64,
        v132: 0_i64,
        v1320: 0_i64,
        v1321: 0_i64,
        v1322: 0_i64,
        v1323: 0_i64,
        v1324: 0_i64,
        v1325: 0_i64,
        v1326: 0_i64,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_u64,
        v137: 0_u64,
        v138: 0_i64,
        v139: 0_i32,
        v14: 0_i64,
        v140: 0_i8,
        v141: 0_u64,
        v142: 0_i128,
        v143: 0_i64,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_i64,
        v151: 0_i64,
        v152: 0_u64,
        v153: 0_u64,
        v154: 0_i64,
        v155: 0_i32,
        v156: 0_i8,
        v157: 0_u64,
        v158: 0_i64,
        v159: 0_i128,
        v16: 0_u64,
        v160: 0_u64,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0_i64,
        v165: 0_i64,
        v166: 0_i64,
        v167: 0_i64,
        v168: 0_i64,
        v169: 0_i64,
        v17: 0_u64,
        v170: 0_i64,
        v171: 0_i64,
        v172: 0_i64,
        v173: 0_i64,
        v174: 0_i128,
        v175: 0_i64,
        v176: 0_i64,
        v177: 0_i64,
        v178: 0_i64,
        v179: 0_u64,
        v18: 0.0_f64,
        v180: 0_i64,
        v181: 0_i64,
        v182: 0_i64,
        v183: 0_i64,
        v184: 0_u64,
        v185: 0.0_f64,
        v186: 0_u64,
        v187: 0_i128,
        v188: 0.0_f64,
        v189: 0_u64,
        v19: 0_i64,
        v190: 0_i128,
        v191: 0.0_f64,
        v192: 0.0_f32,
        v193: 0_u64,
        v194: 0_i128,
        v195: 0.0_f64,
        v196: false,
        v197: 0_i64,
        v198: 0.0_f64,
        v199: 0_u64,
        v20: 0_i64,
        v200: 0_i64,
        v201: 0_u64,
        v202: 0_u64,
        v203: 0_i128,
        v204: 0.0_f64,
        v205: 0_u64,
        v206: 0_i128,
        v207: 0.0_f64,
        v208: 0_u64,
        v209: 0_i128,
        v21: 0_u64,
        v210: 0.0_f64,
        v211: 0_i128,
        v212: 0.0_f64,
        v213: 0_i64,
        v214: 0_i64,
        v215: 0_i64,
        v217: 0_u64,
        v218: 0_u64,
        v219: 0_i64,
        v22: 0_u8,
        v220: 0_u64,
        v221: 0.0_f64,
        v222: 0.0_f64,
        v223: 0.0_f64,
        v224: 0_i128,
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
        v236: 0_i64,
        v237: 0_i128,
        v238: 0_i64,
        v239: 0_i64,
        v24: 0_u64,
        v240: 0_i64,
        v241: 0_i64,
        v242: 0_i64,
        v243: 0_i64,
        v244: 0.0_f64,
        v245: 0_i8,
        v246: 0_i64,
        v247: 0_i64,
        v248: 0_i64,
        v249: 0_i64,
        v25: 0_i64,
        v250: 0_i64,
        v251: 0_i64,
        v252: 0_i64,
        v253: 0_u64,
        v254: 0_i128,
        v255: 0.0_f64,
        v256: false,
        v257: 0_i8,
        v258: false,
        v259: 0_u64,
        v26: 0_i64,
        v260: 0_i128,
        v261: 0.0_f64,
        v262: 0_i64,
        v263: 0_i128,
        v264: 0_i64,
        v265: 0_i128,
        v266: 0_u64,
        v267: 0_u64,
        v268: 0_i8,
        v269: 0_u64,
        v27: 0_u64,
        v270: 0_i128,
        v271: 0.0_f64,
        v272: false,
        v273: 0_i128,
        v274: 0_i64,
        v275: 0_u64,
        v276: 0_u64,
        v277: 0_i128,
        v278: 0_i64,
        v279: 0_u64,
        v28: 0_i8,
        v280: 0.0_f64,
        v281: 0.0_f64,
        v282: 0_i64,
        v283: 0_u64,
        v284: 0_u64,
        v285: 0_i128,
        v286: 0.0_f64,
        v287: 0_i64,
        v288: 0_i64,
        v289: 0_i64,
        v29: 0_u64,
        v290: 0_u64,
        v291: 0_u64,
        v292: 0_i64,
        v293: 0_i64,
        v294: 0_i64,
        v295: 0_i64,
        v296: 0_u64,
        v297: 0_i64,
        v298: 0_i64,
        v299: 0_i64,
        v30: 0_u64,
        v300: 0_i64,
        v301: 0_i64,
        v302: 0_i64,
        v303: 0_i64,
        v304: 0_i64,
        v305: 0_i64,
        v306: 0_i128,
        v307: 0_i128,
        v308: 0_i128,
        v309: 0_i64,
        v31: 0_i64,
        v310: 0_i64,
        v311: 0_i64,
        v312: 0_i64,
        v313: 0_u64,
        v314: 0_u64,
        v315: 0_i32,
        v316: 0_i8,
        v317: 0_i64,
        v318: 0_i64,
        v319: 0_i64,
        v32: 0_u64,
        v320: 0_i64,
        v321: false,
        v322: 0_i64,
        v323: 0.0_f64,
        v324: 0_i64,
        v325: 0_i128,
        v326: 0_i64,
        v327: 0_i64,
        v328: 0_u64,
        v329: 0_u64,
        v33: 0_u64,
        v330: 0_i32,
        v331: 0_i8,
        v332: 0_i128,
        v333: 0_u8,
        v334: 0_i64,
        v335: 0_i64,
        v336: 0_i64,
        v337: 0_i64,
        v338: 0_i64,
        v339: 0_i64,
        v34: 0_i8,
        v340: 0_u64,
        v341: 0_u64,
        v342: 0_i32,
        v343: 0_i8,
        v344: 0_i128,
        v345: 0_i64,
        v346: 0_i64,
        v347: 0_i64,
        v348: 0_i64,
        v349: 0_i64,
        v35: 0_i8,
        v350: 0_i64,
        v351: 0_u64,
        v352: 0_u64,
        v353: 0_i32,
        v354: 0_i8,
        v355: 0_i128,
        v356: 0_i64,
        v357: 0_i64,
        v358: 0_i64,
        v359: 0_i64,
        v36: 0_u64,
        v360: 0_i64,
        v361: 0_i64,
        v362: 0_i64,
        v363: 0_i64,
        v364: 0_i64,
        v365: 0_i64,
        v366: 0_i64,
        v367: 0_u64,
        v368: 0_u64,
        v369: 0_i64,
        v37: 0.0_f64,
        v370: 0_i32,
        v371: 0_i8,
        v372: 0.0_f64,
        v373: 0_i64,
        v374: 0_i128,
        v375: 0_u64,
        v376: 0_i64,
        v377: 0_u64,
        v378: 0_i64,
        v379: 0_i64,
        v38: 0_u64,
        v380: 0.0_f64,
        v381: 0_i64,
        v382: 0_i64,
        v383: 0_i64,
        v384: 0_u64,
        v385: 0_i128,
        v386: 0.0_f64,
        v387: 0_u8,
        v388: 0_i64,
        v389: 0_i32,
        v39: 0_u64,
        v390: 0.0_f64,
        v391: 0_i128,
        v392: 0_i8,
        v393: 0_i64,
        v394: 0_i64,
        v395: 0_i64,
        v396: 0_u64,
        v397: 0_u64,
        v398: 0_i32,
        v399: 0_i8,
        v40: 0_i8,
        v400: 0_i8,
        v401: 0_i32,
        v402: 0_i64,
        v403: 0_i64,
        v404: 0_i64,
        v405: 0_i64,
        v406: 0_u64,
        v407: 0_u64,
        v408: 0_i32,
        v409: 0_i8,
        v41: 0_i64,
        v410: 0_i8,
        v411: 0.0_f64,
        v412: 0_i64,
        v413: 0_i64,
        v414: 0_i64,
        v415: 0_u64,
        v416: 0_u64,
        v417: 0_i32,
        v418: 0_i8,
        v419: 0_i8,
        v42: 0_i64,
        v420: 0_i32,
        v421: 0_i64,
        v422: 0_i64,
        v423: 0_i64,
        v424: 0_i64,
        v425: 0_u64,
        v426: 0_u64,
        v427: 0_i32,
        v428: 0_i8,
        v429: 0_i32,
        v43: 0_i64,
        v430: 0_i64,
        v431: 0_i64,
        v432: 0_u64,
        v433: 0_u64,
        v434: 0_i64,
        v435: 0_i32,
        v436: 0_i8,
        v437: 0_u32,
        v438: 0_i64,
        v439: 0_i64,
        v44: 0_u64,
        v440: 0_u64,
        v441: 0_u64,
        v442: 0_i64,
        v443: 0_i32,
        v444: 0_i8,
        v445: 0_u32,
        v446: 0_i64,
        v447: 0_i64,
        v448: 0_i64,
        v449: 0_u64,
        v45: 0_i64,
        v450: 0_u64,
        v451: 0_i32,
        v452: 0_i8,
        v453: 0_i8,
        v454: 0_i32,
        v455: 0_i64,
        v456: 0_i32,
        v457: 0_i64,
        v458: 0_i128,
        v459: 0_i64,
        v46: 0_i64,
        v460: 0_i64,
        v461: 0_i64,
        v462: 0_i64,
        v463: 0_i64,
        v464: 0_i64,
        v465: 0_i64,
        v466: 0_u64,
        v467: 0_u64,
        v468: 0_i32,
        v469: 0_i8,
        v47: 0_i64,
        v470: 0_i64,
        v471: 0_i128,
        v472: 0_i64,
        v473: 0_i64,
        v474: 0_i64,
        v475: 0_i64,
        v476: 0_i64,
        v477: 0_u64,
        v478: 0_u64,
        v479: 0_i64,
        v48: 0_i64,
        v480: 0_i32,
        v481: 0_i8,
        v482: 0_i128,
        v483: 0_i64,
        v484: 0_i64,
        v485: 0_i64,
        v486: 0_i64,
        v487: 0_i64,
        v488: 0_i64,
        v489: 0_u64,
        v49: 0_i64,
        v490: 0_u64,
        v491: 0_i64,
        v492: 0_i32,
        v493: 0_i8,
        v494: 0_i128,
        v495: 0_i64,
        v496: 0_i64,
        v497: 0_i64,
        v498: 0_i64,
        v499: 0_i64,
        v50: 0_i128,
        v500: 0_i64,
        v501: 0_u64,
        v502: 0_u64,
        v503: 0_i64,
        v504: 0_i32,
        v505: 0_i8,
        v506: 0_i128,
        v507: 0_i64,
        v508: 0_i64,
        v509: 0_i64,
        v51: 0_i64,
        v510: 0_i8,
        v511: 0_i64,
        v512: 0_i64,
        v513: 0_u64,
        v514: 0_u64,
        v515: 0_i64,
        v516: 0_i32,
        v517: 0_i8,
        v518: 0_i64,
        v519: 0_i128,
        v52: 0_i64,
        v520: 0_u64,
        v521: 0_i64,
        v522: 0_i64,
        v523: 0_u64,
        v524: 0_u64,
        v525: 0_i32,
        v526: 0_i8,
        v527: 0_i32,
        v528: 0_i64,
        v529: 0_i64,
        v53: 0_i64,
        v530: 0.0_f64,
        v531: 0_i64,
        v532: 0_i64,
        v533: 0_i64,
        v534: 0_u64,
        v535: 0_i64,
        v536: 0_u64,
        v537: 0_u8,
        v538: 0_u64,
        v539: 0_i128,
        v54: 0_i64,
        v540: 0.0_f64,
        v541: 0_u64,
        v542: 0_i128,
        v543: 0.0_f64,
        v544: 0_u64,
        v545: 0_i128,
        v546: 0.0_f64,
        v547: 0_i128,
        v548: 0_u64,
        v549: 0_u64,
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
        v559: 0_i128,
        v56: 0_i64,
        v560: 0_i64,
        v561: 0_i64,
        v562: 0_i64,
        v563: 0_i128,
        v564: 0_i64,
        v565: 0_i128,
        v566: 0_i128,
        v567: 0_i64,
        v568: 0_u64,
        v569: 0_u64,
        v57: 0_i64,
        v570: 0_i64,
        v571: 0_i32,
        v572: 0.0_f64,
        v573: 0_i8,
        v574: false,
        v576: 0.0_f64,
        v577: 0_i64,
        v578: 0_i128,
        v579: 0_i64,
        v58: 0_u64,
        v580: 0_i64,
        v581: 0_i64,
        v582: 0_i64,
        v583: 0_i64,
        v584: 0_i64,
        v585: 0_u64,
        v586: 0_u64,
        v587: 0_i64,
        v588: 0_i32,
        v589: 0_i8,
        v59: 0_i64,
        v590: 0_i128,
        v591: 0_i64,
        v592: 0_i64,
        v593: 0_i64,
        v594: 0_i64,
        v595: 0_i64,
        v596: 0_i64,
        v597: 0_u64,
        v598: 0_u64,
        v599: 0_i32,
        v6: 0_i64,
        v60: 0_i64,
        v600: 0_i8,
        v601: 0_i64,
        v602: 0_i64,
        v603: 0_i64,
        v604: 0_u64,
        v605: 0_u64,
        v606: 0_i32,
        v607: 0_i8,
        v608: 0_i64,
        v609: 0_i128,
        v61: 0.0_f64,
        v610: 0_i64,
        v611: 0_i64,
        v612: 0_i64,
        v613: 0_i64,
        v614: 0_i64,
        v615: 0_i64,
        v616: 0_i64,
        v617: 0_u64,
        v618: 0_u64,
        v619: 0_i32,
        v620: 0_i8,
        v621: 0_i64,
        v622: 0_i128,
        v623: 0_i64,
        v624: 0_i64,
        v625: 0_i64,
        v626: 0_i64,
        v627: 0_i64,
        v628: 0_i64,
        v629: 0_i64,
        v63: 0_i64,
        v630: 0_u64,
        v631: 0_u64,
        v632: 0_i32,
        v633: 0_i8,
        v634: 0_i64,
        v635: 0_i128,
        v636: 0_i64,
        v637: 0_i64,
        v638: 0_i64,
        v639: 0_i64,
        v64: 0_i32,
        v640: 0_i64,
        v641: 0_i64,
        v642: 0_i64,
        v643: 0_i64,
        v644: 0_i64,
        v645: 0_u64,
        v646: 0_u64,
        v647: 0_i32,
        v648: 0_i8,
        v649: 0_i64,
        v65: 0_i64,
        v650: 0_i128,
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
        v660: 0_i8,
        v661: 0_i64,
        v662: 0_i64,
        v663: 0_u64,
        v664: 0_u64,
        v665: 0_i64,
        v666: 0_i32,
        v667: 0_i8,
        v668: 0_i128,
        v669: 0_i64,
        v67: 0_i32,
        v670: 0_i64,
        v671: 0_i64,
        v672: 0_i64,
        v673: 0_i64,
        v674: 0_i64,
        v675: 0_u64,
        v676: 0_u64,
        v677: 0_i64,
        v678: 0_i32,
        v679: 0_i8,
        v68: 0.0_f64,
        v680: 0_i128,
        v681: 0_i64,
        v682: 0_i64,
        v683: 0_i64,
        v684: 0_i64,
        v685: 0_i64,
        v686: 0_i64,
        v687: 0_u64,
        v688: 0_u64,
        v689: 0_i64,
        v69: 0_u64,
        v690: 0_i32,
        v691: 0_i8,
        v692: 0_i128,
        v693: 0_i64,
        v694: 0_i64,
        v695: 0_i64,
        v696: 0_u64,
        v697: 0_u64,
        v698: 0_i64,
        v699: 0_i32,
        v7: 0_i64,
        v70: 0.0_f64,
        v700: 0.0_f64,
        v701: 0_i8,
        v703: 0.0_f64,
        v704: 0_i64,
        v705: 0_i128,
        v706: 0_i64,
        v707: 0_i64,
        v708: 0_i64,
        v709: 0_i64,
        v71: 0_i64,
        v710: 0_i64,
        v711: 0_i64,
        v712: 0_u64,
        v713: 0_u64,
        v714: 0_i64,
        v715: 0_i32,
        v716: 0_i8,
        v717: 0_i128,
        v718: 0_i64,
        v719: 0_i64,
        v72: 0_i64,
        v720: 0_i64,
        v721: 0_i64,
        v722: 0_i64,
        v723: 0_i64,
        v724: 0_u64,
        v725: 0_u64,
        v726: 0_i32,
        v727: 0_i8,
        v728: 0_i64,
        v729: 0_i64,
        v73: 0_i64,
        v730: 0_i64,
        v731: 0_u64,
        v732: 0_u64,
        v733: 0_i32,
        v734: 0_i8,
        v735: 0_i64,
        v736: 0_i128,
        v737: 0_i64,
        v738: 0_i64,
        v739: 0_i64,
        v74: 0_i64,
        v740: 0_i64,
        v741: 0_i64,
        v742: 0_i64,
        v743: 0_i64,
        v744: 0_u64,
        v745: 0_u64,
        v746: 0_i32,
        v747: 0_i8,
        v748: 0_i64,
        v749: 0_i128,
        v75: 0_i64,
        v750: 0_i64,
        v751: 0_i64,
        v752: 0_i64,
        v753: 0_i64,
        v754: 0_i64,
        v755: 0_i64,
        v756: 0_i64,
        v757: 0_u64,
        v758: 0_u64,
        v759: 0_i32,
        v76: 0_i64,
        v760: 0_i8,
        v761: 0_i64,
        v762: 0_i128,
        v763: 0_i64,
        v764: 0_i64,
        v765: 0_i64,
        v766: 0.0_f64,
        v767: 0_i64,
        v768: 0_i64,
        v769: 0_u64,
        v77: 0_i64,
        v770: 0_u64,
        v771: 0_i32,
        v772: 0_i8,
        v773: 0_u64,
        v774: 0.0_f64,
        v775: 0.0_f64,
        v776: 0_i64,
        v777: 0_i64,
        v778: 0_i64,
        v779: 0_i64,
        v78: 0.0_f64,
        v780: 0_i64,
        v781: 0_i64,
        v782: 0_i64,
        v783: 0_i64,
        v784: 0_u64,
        v785: 0_u64,
        v786: 0_i32,
        v787: 0_i8,
        v788: 0_i64,
        v789: 0_u64,
        v79: 0.0_f64,
        v790: 0_i64,
        v791: 0_u64,
        v792: 0.0_f64,
        v793: 0_i64,
        v794: 0_i64,
        v795: 0_i128,
        v796: 0_i32,
        v797: 0_i64,
        v798: 0_i64,
        v799: 0.0_f64,
        v8: 0_i64,
        v80: 0_i64,
        v800: 0_i64,
        v801: 0_i64,
        v802: 0_u64,
        v803: 0_u64,
        v804: 0_i32,
        v805: 0.0_f64,
        v806: 0_i8,
        v807: 0_i32,
        v808: 0_i64,
        v809: 0_i64,
        v81: 0_i64,
        v810: 0_i64,
        v811: 0_i64,
        v812: 0_u64,
        v813: 0_u64,
        v814: 0_i32,
        v815: 0_i8,
        v816: 0_i32,
        v817: 0_i64,
        v818: 0_i8,
        v819: 0_i64,
        v82: 0_i64,
        v820: 0_i8,
        v821: 0_i64,
        v822: 0_i64,
        v823: 0.0_f64,
        v824: 0_i64,
        v825: 0_i128,
        v826: 0_i128,
        v827: 0_i64,
        v828: 0_i64,
        v829: 0_i64,
        v83: 0_i64,
        v830: 0_i64,
        v831: 0_i128,
        v832: 0_i128,
        v833: 0_i64,
        v834: 0_i128,
        v835: 0_i128,
        v836: 0_i128,
        v837: 0_i64,
        v838: 0_i64,
        v839: 0_i64,
        v84: 0.0_f64,
        v840: 0_i64,
        v841: 0_i64,
        v842: 0_i64,
        v843: 0_u64,
        v844: 0_u64,
        v845: 0_i32,
        v846: 0_i8,
        v847: 0_i128,
        v848: 0_i64,
        v849: 0_i64,
        v85: 0_i64,
        v850: 0_i64,
        v851: 0_i64,
        v852: 0_i64,
        v853: 0_i64,
        v854: 0_i64,
        v855: 0_i64,
        v856: 0_i64,
        v857: 0_u64,
        v858: 0_i8,
        v859: 0_i64,
        v86: 0_i64,
        v860: 0_i64,
        v861: 0_u64,
        v862: 0_u64,
        v863: 0_i32,
        v864: 0_i8,
        v865: 0_i128,
        v866: 0_i64,
        v867: 0_i64,
        v868: 0_i64,
        v869: 0_i64,
        v87: 0_i64,
        v870: 0_i8,
        v871: 0.0_f64,
        v872: false,
        v873: 0_i128,
        v874: 0_i64,
        v875: 0_i64,
        v876: 0_u64,
        v877: 0_u64,
        v878: 0_i32,
        v879: 0_i8,
        v88: 0_i64,
        v880: 0_i128,
        v881: 0_i64,
        v882: 0_i64,
        v883: 0_i64,
        v884: 0_i64,
        v885: 0_i64,
        v886: 0_i64,
        v887: 0_u64,
        v888: 0_u64,
        v889: 0_i32,
        v89: 0_i64,
        v890: 0_i8,
        v891: 0_i128,
        v892: 0_i64,
        v893: 0_i64,
        v894: 0_i64,
        v895: 0_i64,
        v896: 0_i64,
        v897: 0_i64,
        v898: 0_u64,
        v899: 0_u64,
        v9: 0_i64,
        v90: 0_i64,
        v900: 0_i32,
        v901: 0_i8,
        v902: 0_i128,
        v903: 0_i64,
        v904: 0_i64,
        v905: 0_i64,
        v906: 0_i64,
        v907: 0_i64,
        v908: 0_i64,
        v909: 0_i64,
        v91: 0_i8,
        v910: 0_i64,
        v911: 0_i64,
        v912: 0_i64,
        v913: 0_i64,
        v914: 0_i64,
        v915: 0_i64,
        v916: 0_i8,
        v917: 0_i64,
        v918: 0_i64,
        v919: 0_u64,
        v92: 0_u64,
        v920: 0_u64,
        v921: 0_i32,
        v922: 0_i8,
        v923: 0_i128,
        v924: 0_i64,
        v925: 0_i64,
        v926: 0_i64,
        v927: 0_i64,
        v928: 0_i64,
        v929: 0_i64,
        v93: 0_i64,
        v930: 0_i64,
        v931: 0_i64,
        v932: 0_i64,
        v933: 0_i128,
        v934: 0_i8,
        v935: 0_i64,
        v936: 0_i64,
        v937: 0_i64,
        v938: 0_i64,
        v939: 0_u64,
        v94: 0_i64,
        v940: 0_u64,
        v941: 0_i64,
        v942: 0_i32,
        v943: 0_i8,
        v944: 0_i64,
        v945: 0_i128,
        v946: 0_i64,
        v947: 0_i64,
        v948: 0_i64,
        v949: 0_i64,
        v95: 0_i64,
        v950: 0_i64,
        v951: 0_i64,
        v952: 0_i64,
        v953: 0_i64,
        v954: 0_i64,
        v955: 0_u64,
        v956: 0_i8,
        v957: 0_i64,
        v958: 0_i64,
        v959: 0_i64,
        v96: 0_u64,
        v960: 0_i64,
        v961: 0_u64,
        v962: 0_u64,
        v963: 0_i64,
        v964: 0_i32,
        v965: 0_i8,
        v966: 0_i64,
        v967: 0_i128,
        v968: 0_i64,
        v969: 0_i64,
        v97: 0_u64,
        v970: 0_i64,
        v971: 0_i64,
        v972: 0_i64,
        v973: 0_i64,
        v974: 0_i64,
        v975: 0_i64,
        v976: 0_i64,
        v977: 0_u64,
        v978: 0_i8,
        v979: 0_i64,
        v98: 0_i32,
        v980: 0_i64,
        v981: 0_i64,
        v982: 0_i64,
        v983: 0_u64,
        v984: 0_u64,
        v985: 0_i64,
        v986: 0_i32,
        v987: 0_i8,
        v988: 0_i64,
        v989: 0_i128,
        v99: 0_i8,
        v990: 0_i64,
        v991: 0_i64,
        v992: 0_i64,
        v993: 0_i64,
        v994: 0_i64,
        v995: 0_i64,
        v996: 0_i64,
        v997: 0_i64,
        v998: 0_i64,
        v999: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_863ca0_part0(&mut l, _pc),
            1 => sub_863ca0_part1(&mut l, _pc),
            2 => sub_863ca0_part2(&mut l, _pc),
            3 => sub_863ca0_part3(&mut l, _pc),
            4 => sub_863ca0_part4(&mut l, _pc),
            5 => sub_863ca0_part5(&mut l, _pc),
            6 => sub_863ca0_part6(&mut l, _pc),
            7 => sub_863ca0_part7(&mut l, _pc),
            8 => sub_863ca0_part8(&mut l, _pc),
            9 => sub_863ca0_part9(&mut l, _pc),
            10 => sub_863ca0_part10(&mut l, _pc),
            11 => sub_863ca0_part11(&mut l, _pc),
            12 => sub_863ca0_part12(&mut l, _pc),
            13 => sub_863ca0_part13(&mut l, _pc),
            14 => sub_863ca0_part14(&mut l, _pc),
            15 => sub_863ca0_part15(&mut l, _pc),
            16 => sub_863ca0_part16(&mut l, _pc),
            17 => sub_863ca0_part17(&mut l, _pc),
            18 => sub_863ca0_part18(&mut l, _pc),
            19 => sub_863ca0_part19(&mut l, _pc),
            20 => sub_863ca0_part20(&mut l, _pc),
            21 => sub_863ca0_part21(&mut l, _pc),
            22 => sub_863ca0_part22(&mut l, _pc),
            23 => sub_863ca0_part23(&mut l, _pc),
            24 => sub_863ca0_part24(&mut l, _pc),
            25 => sub_863ca0_part25(&mut l, _pc),
            26 => sub_863ca0_part26(&mut l, _pc),
            27 => sub_863ca0_part27(&mut l, _pc),
            28 => sub_863ca0_part28(&mut l, _pc),
            29 => sub_863ca0_part29(&mut l, _pc),
            30 => sub_863ca0_part30(&mut l, _pc),
            31 => sub_863ca0_part31(&mut l, _pc),
            32 => sub_863ca0_part32(&mut l, _pc),
            33 => sub_863ca0_part33(&mut l, _pc),
            34 => sub_863ca0_part34(&mut l, _pc),
            35 => sub_863ca0_part35(&mut l, _pc),
            36 => sub_863ca0_part36(&mut l, _pc),
            37 => sub_863ca0_part37(&mut l, _pc),
            38 => sub_863ca0_part38(&mut l, _pc),
            39 => sub_863ca0_part39(&mut l, _pc),
            40 => sub_863ca0_part40(&mut l, _pc),
            41 => sub_863ca0_part41(&mut l, _pc),
            42 => sub_863ca0_part42(&mut l, _pc),
            43 => sub_863ca0_part43(&mut l, _pc),
            44 => sub_863ca0_part44(&mut l, _pc),
            45 => sub_863ca0_part45(&mut l, _pc),
            46 => sub_863ca0_part46(&mut l, _pc),
            47 => sub_863ca0_part47(&mut l, _pc),
            48 => sub_863ca0_part48(&mut l, _pc),
            49 => sub_863ca0_part49(&mut l, _pc),
            50 => sub_863ca0_part50(&mut l, _pc),
            51 => sub_863ca0_part51(&mut l, _pc),
            52 => sub_863ca0_part52(&mut l, _pc),
            53 => sub_863ca0_part53(&mut l, _pc),
            54 => sub_863ca0_part54(&mut l, _pc),
            55 => sub_863ca0_part55(&mut l, _pc),
            56 => sub_863ca0_part56(&mut l, _pc),
            57 => sub_863ca0_part57(&mut l, _pc),
            58 => sub_863ca0_part58(&mut l, _pc),
            59 => sub_863ca0_part59(&mut l, _pc),
            60 => sub_863ca0_part60(&mut l, _pc),
            61 => sub_863ca0_part61(&mut l, _pc),
            62 => sub_863ca0_part62(&mut l, _pc),
            63 => sub_863ca0_part63(&mut l, _pc),
            64 => sub_863ca0_part64(&mut l, _pc),
            65 => sub_863ca0_part65(&mut l, _pc),
            66 => sub_863ca0_part66(&mut l, _pc),
            67 => sub_863ca0_part67(&mut l, _pc),
            68 => sub_863ca0_part68(&mut l, _pc),
            69 => sub_863ca0_part69(&mut l, _pc),
            70 => sub_863ca0_part70(&mut l, _pc),
            71 => sub_863ca0_part71(&mut l, _pc),
            72 => sub_863ca0_part72(&mut l, _pc),
            73 => sub_863ca0_part73(&mut l, _pc),
            74 => sub_863ca0_part74(&mut l, _pc),
            75 => sub_863ca0_part75(&mut l, _pc),
            76 => sub_863ca0_part76(&mut l, _pc),
            77 => sub_863ca0_part77(&mut l, _pc),
            78 => sub_863ca0_part78(&mut l, _pc),
            79 => sub_863ca0_part79(&mut l, _pc),
            80 => sub_863ca0_part80(&mut l, _pc),
            81 => sub_863ca0_part81(&mut l, _pc),
            82 => sub_863ca0_part82(&mut l, _pc),
            83 => sub_863ca0_part83(&mut l, _pc),
            84 => sub_863ca0_part84(&mut l, _pc),
            85 => sub_863ca0_part85(&mut l, _pc),
            86 => sub_863ca0_part86(&mut l, _pc),
            87 => sub_863ca0_part87(&mut l, _pc),
            88 => sub_863ca0_part88(&mut l, _pc),
            89 => sub_863ca0_part89(&mut l, _pc),
            90 => sub_863ca0_part90(&mut l, _pc),
            91 => sub_863ca0_part91(&mut l, _pc),
            92 => sub_863ca0_part92(&mut l, _pc),
            93 => sub_863ca0_part93(&mut l, _pc),
            94 => sub_863ca0_part94(&mut l, _pc),
            95 => sub_863ca0_part95(&mut l, _pc),
            96 => sub_863ca0_part96(&mut l, _pc),
            97 => sub_863ca0_part97(&mut l, _pc),
            98 => sub_863ca0_part98(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}
