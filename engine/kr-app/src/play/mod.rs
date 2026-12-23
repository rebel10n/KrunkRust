// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-app/src/play/mod.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

pub mod assets;
pub mod avatars;
pub mod bench;
pub mod boot_assets;
pub mod cam;
pub mod collector;
pub mod conn;
pub mod customize_slot;
pub mod demo;
pub mod filepick;
pub mod flow;
pub mod front;
pub mod hitboxes;
pub mod host;
pub mod hotkeys;
pub mod iokill;
pub mod ioleaders;
pub mod iominimap;
pub mod iomobile;
pub mod iopay;
pub mod ioui;
pub mod mapgen;
pub mod mini_board;
pub mod ranked;
pub mod sandbox;
pub mod script;
pub mod settings_apply;
pub mod share;
pub mod simev;
pub mod spectate;
pub mod uisock;
pub mod uivideo;
pub mod vdec;
pub mod video;
pub mod voice;
pub mod wars;

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=2026 | chunks=51
#[allow(dead_code)]
struct Locals5C6690 {
    a1: i128,
    si128: i128,
    v10: i64,
    v100: i64,
    v1000: i64,
    v1001: i64,
    v1002: i128,
    v1003: i64,
    v1004: i128,
    v1005: i64,
    v1006: i64,
    v1007: i64,
    v1008: i64,
    v1009: i64,
    v101: i64,
    v1010: i128,
    v1011: i128,
    v1012: i64,
    v1013: i128,
    v1014: i64,
    v1015: i64,
    v1016: i64,
    v1017: i128,
    v1018: i64,
    v1019: i128,
    v102: i64,
    v1020: i64,
    v1023: i128,
    v1024: i128,
    v1025: i64,
    v1026: i128,
    v1027: i64,
    v1028: i128,
    v1029: i128,
    v103: i64,
    v1030: i64,
    v1031: i128,
    v1032: i128,
    v1033: i128,
    v1034: i128,
    v1035: i64,
    v1036: i128,
    v1037: i128,
    v1038: i64,
    v1039: i128,
    v104: i64,
    v1040: i64,
    v1041: i128,
    v1042: i64,
    v1043: i128,
    v1044: i64,
    v1045: i128,
    v1046: i64,
    v1047: i64,
    v1048: i128,
    v1049: i64,
    v105: i64,
    v1050: i128,
    v1051: i64,
    v1053: i64,
    v1054: i128,
    v1055: i64,
    v1056: i64,
    v1057: i128,
    v1058: i128,
    v1059: i128,
    v106: i64,
    v1060: i128,
    v1061: i128,
    v1062: i128,
    v1063: i128,
    v1064: i128,
    v1065: i128,
    v1066: i128,
    v1067: i128,
    v1068: i128,
    v1069: i64,
    v107: i64,
    v1070: i64,
    v1072: i128,
    v1073: i64,
    v1074: i128,
    v1075: i128,
    v1076: i128,
    v1077: i64,
    v1078: i128,
    v1079: i64,
    v108: i64,
    v1080: i128,
    v1081: i64,
    v1082: i128,
    v1083: i128,
    v1084: i64,
    v1085: i64,
    v1086: i64,
    v1087: i16,
    v1088: u32,
    v1089: i8,
    v109: i64,
    v1090: i32,
    v1091: i8,
    v1092: i64,
    v1093: i64,
    v1094: i32,
    v1095: i8,
    v1096: i8,
    v1097: i64,
    v1098: i128,
    v1099: i64,
    v11: i64,
    v110: i64,
    v1100: u64,
    v1101: i64,
    v1102: i64,
    v1103: i64,
    v1104: i128,
    v1105: i64,
    v1107: i128,
    v1108: i64,
    v1109: i64,
    v111: bool,
    v1110: i64,
    v1111: i64,
    v1112: i64,
    v1113: i64,
    v1114: i64,
    v1115: i128,
    v1116: i64,
    v1117: i64,
    v1118: i64,
    v1119: i64,
    v112: i64,
    v1120: i64,
    v1121: i64,
    v1122: i128,
    v1123: i64,
    v1124: i64,
    v1125: i128,
    v1126: i64,
    v1127: i128,
    v1128: i64,
    v1129: i128,
    v113: i64,
    v1130: i64,
    v1131: i128,
    v1132: i64,
    v1133: i64,
    v1134: i8,
    v1135: u8,
    v1136: i64,
    v1137: i64,
    v1138: i64,
    v1139: i64,
    v114: i8,
    v1140: i64,
    v1141: i64,
    v1142: i64,
    v1143: i64,
    v1144: i64,
    v1145: i64,
    v1146: i64,
    v1147: i64,
    v1148: i64,
    v1149: i64,
    v115: i8,
    v1150: i64,
    v1151: i64,
    v1152: i64,
    v1153: i64,
    v1154: i64,
    v1155: i64,
    v1156: i64,
    v1157: i64,
    v1158: i64,
    v1159: i64,
    v116: i64,
    v1160: i64,
    v1161: i64,
    v1162: i64,
    v1163: i64,
    v1164: i64,
    v1165: i64,
    v1166: i64,
    v1167: i64,
    v1168: i64,
    v1169: i64,
    v117: i128,
    v1170: i64,
    v1171: i64,
    v1172: i64,
    v1173: i64,
    v1174: i64,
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
    v1184: i64,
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
    v1195: i64,
    v1196: i64,
    v1197: i64,
    v1198: i64,
    v1199: i64,
    v12: i64,
    v120: i64,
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
    v1222: i64,
    v1223: i64,
    v1224: i64,
    v1225: i64,
    v1226: i64,
    v1227: i64,
    v1228: i64,
    v1229: i64,
    v123: i64,
    v1230: i64,
    v1231: i64,
    v1232: i64,
    v1233: i64,
    v1234: i64,
    v1235: i64,
    v1236: i64,
    v1237: i64,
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
    v125: i64,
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
    v126: i64,
    v1260: i64,
    v1261: i64,
    v1262: i64,
    v1263: i64,
    v1264: i64,
    v1265: i64,
    v1266: i64,
    v1267: i64,
    v1268: i64,
    v1269: i64,
    v127: i64,
    v1270: i64,
    v1271: i64,
    v1272: i64,
    v1273: i64,
    v1274: i64,
    v1275: i64,
    v1276: i64,
    v1277: i64,
    v1278: i64,
    v1279: i64,
    v128: i64,
    v1280: i64,
    v1281: i64,
    v1282: i64,
    v1283: i64,
    v1284: i64,
    v1285: i64,
    v1286: i64,
    v1287: i64,
    v1288: i64,
    v1289: i64,
    v129: i64,
    v1290: i64,
    v1291: i64,
    v1292: i64,
    v1293: i64,
    v1294: i64,
    v1295: i64,
    v1296: i64,
    v1297: i64,
    v1298: i64,
    v1299: i64,
    v13: i64,
    v130: i64,
    v1300: i64,
    v1301: i64,
    v1302: i64,
    v1303: i64,
    v1304: i64,
    v1305: i64,
    v1306: i64,
    v1307: i64,
    v1308: i64,
    v1309: i64,
    v131: i64,
    v1310: i64,
    v1311: i64,
    v1312: i64,
    v1313: i64,
    v1314: i64,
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
    v1327: i64,
    v1328: i64,
    v1329: i64,
    v133: i64,
    v1330: i64,
    v1331: i64,
    v1332: i64,
    v1333: i64,
    v1334: i64,
    v1335: i64,
    v1336: i64,
    v1337: i64,
    v1338: i64,
    v1339: i64,
    v134: i64,
    v1340: i64,
    v1341: i64,
    v1342: i64,
    v1343: i64,
    v1344: i64,
    v1345: i64,
    v1346: i64,
    v1347: i64,
    v1348: i64,
    v1349: i64,
    v135: i64,
    v1350: i64,
    v1351: i64,
    v1352: i64,
    v1353: i64,
    v1354: i64,
    v1355: i64,
    v1356: i64,
    v1357: i64,
    v1358: i64,
    v1359: i64,
    v136: bool,
    v1360: i64,
    v1361: i64,
    v1362: i64,
    v1363: i64,
    v1364: i64,
    v1365: i64,
    v1366: i64,
    v1367: i64,
    v1368: i64,
    v1369: i64,
    v137: i64,
    v1370: i64,
    v1371: i64,
    v1372: i64,
    v1373: i64,
    v1374: i64,
    v1375: i64,
    v1376: i64,
    v1377: i64,
    v1378: i64,
    v1379: i64,
    v138: i64,
    v1380: i64,
    v1381: i64,
    v1382: i64,
    v1383: i64,
    v1384: i64,
    v1385: i64,
    v1386: i64,
    v1387: i64,
    v1388: i64,
    v1389: i64,
    v139: i64,
    v1390: i64,
    v1391: i64,
    v1392: i64,
    v1393: i64,
    v1394: i64,
    v1395: i64,
    v1396: i64,
    v1397: i64,
    v1398: i64,
    v1399: i64,
    v14: i64,
    v140: i128,
    v1400: i64,
    v1401: i64,
    v1402: i64,
    v1403: i64,
    v1404: i64,
    v1405: i64,
    v1406: i64,
    v1407: i64,
    v1408: i64,
    v1409: i64,
    v141: i64,
    v1410: i64,
    v1411: i64,
    v1412: i64,
    v1413: i64,
    v1414: i64,
    v1415: i64,
    v1416: i64,
    v1417: i64,
    v1418: i64,
    v1419: i64,
    v142: i64,
    v1420: i64,
    v1421: i64,
    v1422: i64,
    v1423: i64,
    v1424: i64,
    v1425: i64,
    v1426: i64,
    v1427: i64,
    v1428: i64,
    v1429: i64,
    v143: i64,
    v1430: i64,
    v1431: i64,
    v1432: i64,
    v1433: i64,
    v1434: i64,
    v1435: i8,
    v1436: i128,
    v1437: i64,
    v1438: i128,
    v1439: i128,
    v1440: i64,
    v1441: i16,
    v1442: i8,
    v1443: i128,
    v1444: i128,
    v1445: i128,
    v1446: i128,
    v1447: i16,
    v1448: i8,
    v1449: i8,
    v145: i32,
    v1450: i64,
    v1451: i64,
    v1452: i64,
    v1453: i16,
    v1454: i64,
    v1455: i64,
    v1456: i64,
    v1457: i64,
    v1458: i64,
    v1459: i64,
    v146: i64,
    v1460: i64,
    v1461: i64,
    v1462: i64,
    v1463: i128,
    v1464: i32,
    v1465: f64,
    v1466: i64,
    v1467: i64,
    v1468: i64,
    v1469: i64,
    v147: i64,
    v1470: i64,
    v1472: i128,
    v1473: i32,
    v1474: i16,
    v1475: i8,
    v1476: i128,
    v1478: i128,
    v1479: i32,
    v148: i64,
    v1480: i16,
    v1481: i8,
    v1482: i64,
    v1483: i128,
    v1484: i128,
    v1485: i128,
    v1486: i64,
    v1487: i128,
    v1488: i64,
    v1489: i128,
    v149: i64,
    v1490: i64,
    v1491: i64,
    v1492: i64,
    v1493: i32,
    v1494: i32,
    v1495: i32,
    v1496: i32,
    v1497: i8,
    v1498: i8,
    v1499: i16,
    v15: i64,
    v150: i64,
    v1500: i8,
    v1501: i8,
    v1502: i64,
    v1503: i32,
    v1504: i64,
    v1505: i32,
    v1506: i64,
    v1507: i128,
    v1508: i64,
    v1509: i64,
    v151: i8,
    v1510: i64,
    v1511: i64,
    v1512: i128,
    v1513: i128,
    v1514: i64,
    v1515: u64,
    v1516: i128,
    v1517: i64,
    v1518: i128,
    v1519: i64,
    v152: u64,
    v1520: i128,
    v1521: i64,
    v1522: i128,
    v1523: i64,
    v1524: i128,
    v1525: i128,
    v1526: i64,
    v1527: i128,
    v1528: u64,
    v1529: i128,
    v153: i32,
    v1530: i128,
    v1531: i128,
    v1532: i64,
    v1533: i128,
    v1535: i64,
    v1536: i128,
    v1537: i64,
    v1538: i32,
    v1539: i32,
    v154: i64,
    v1540: i128,
    v1541: i128,
    v1542: i128,
    v1543: i128,
    v1544: i128,
    v1545: i128,
    v1546: i128,
    v1547: i128,
    v1548: i64,
    v1549: i64,
    v155: i64,
    v1550: i8,
    v1551: i128,
    v1552: i128,
    v1553: i64,
    v1554: i32,
    v1555: i8,
    v1556: i64,
    v1557: i128,
    v1558: i128,
    v1559: i8,
    v156: i8,
    v1560: i8,
    v1561: i16,
    v1562: i8,
    v157: u64,
    v158: i64,
    v159: i64,
    v16: i64,
    v160: i64,
    v161: i64,
    v162: i64,
    v163: i64,
    v164: i64,
    v165: i64,
    v166: i64,
    v167: u32,
    v168: u32,
    v169: i64,
    v17: i64,
    v170: i64,
    v171: u64,
    v172: i64,
    v173: i128,
    v174: i128,
    v176: i64,
    v177: f64,
    v178: i128,
    v179: i64,
    v18: u64,
    v180: u32,
    v182: i64,
    v183: i8,
    v184: i64,
    v185: u64,
    v187: i64,
    v188: i64,
    v189: i64,
    v19: u64,
    v190: i64,
    v191: i64,
    v192: i128,
    v193: i64,
    v194: u64,
    v195: i64,
    v196: i64,
    v197: u8,
    v198: i128,
    v199: i64,
    v20: i64,
    v200: i64,
    v201: i64,
    v202: i32,
    v203: i64,
    v204: i64,
    v205: i64,
    v206: i8,
    v207: i64,
    v208: i64,
    v209: i64,
    v21: u64,
    v210: i64,
    v211: i64,
    v212: i64,
    v213: i64,
    v214: i64,
    v215: u64,
    v216: i64,
    v217: i64,
    v218: i64,
    v219: i64,
    v22: i64,
    v220: u64,
    v221: i64,
    v222: i32,
    v223: i8,
    v224: bool,
    v225: i64,
    v226: i64,
    v227: u64,
    v228: u64,
    v229: i64,
    v23: i64,
    v230: u64,
    v231: i64,
    v232: u64,
    v233: i64,
    v234: i64,
    v235: u64,
    v236: i64,
    v237: i32,
    v238: i64,
    v239: i32,
    v24: i32,
    v240: i32,
    v241: i32,
    v242: i32,
    v243: i64,
    v244: i64,
    v245: i64,
    v246: i64,
    v247: i64,
    v248: i64,
    v249: i64,
    v25: i8,
    v250: u64,
    v251: u64,
    v252: i64,
    v253: i32,
    v254: i8,
    v255: i64,
    v256: i64,
    v257: i64,
    v258: i64,
    v259: i64,
    v26: i64,
    v260: i64,
    v261: i64,
    v262: u64,
    v263: u64,
    v264: i64,
    v265: i32,
    v266: i8,
    v267: i64,
    v268: i64,
    v269: i64,
    v27: i64,
    v270: f64,
    v271: i128,
    v272: f32,
    v273: i64,
    v274: i64,
    v275: i64,
    v276: i64,
    v277: i64,
    v278: i64,
    v279: u64,
    v28: i64,
    v280: u64,
    v281: i64,
    v282: i32,
    v283: i8,
    v284: i64,
    v285: i64,
    v286: i64,
    v287: f64,
    v288: i128,
    v289: f32,
    v29: i64,
    v290: i64,
    v291: i64,
    v292: i64,
    v293: i64,
    v294: i64,
    v295: i64,
    v296: u64,
    v297: u64,
    v298: i64,
    v299: i32,
    v3: i64,
    v30: i64,
    v300: i8,
    v301: i64,
    v302: i64,
    v303: i64,
    v304: i64,
    v305: f64,
    v306: i128,
    v307: f32,
    v308: i64,
    v309: i64,
    v31: i64,
    v310: i64,
    v311: i64,
    v312: u64,
    v313: u64,
    v314: i64,
    v315: i32,
    v316: i8,
    v317: i64,
    v318: i64,
    v319: f64,
    v32: i64,
    v320: i128,
    v321: f32,
    v322: i64,
    v323: i64,
    v324: i64,
    v325: i64,
    v326: i64,
    v327: bool,
    v328: i64,
    v329: i64,
    v33: i64,
    v330: u64,
    v331: i64,
    v332: i64,
    v333: i64,
    v334: i64,
    v335: i64,
    v336: i64,
    v337: u64,
    v338: i32,
    v339: i32,
    v34: u32,
    v340: i64,
    v341: i64,
    v342: i32,
    v343: i64,
    v344: i64,
    v345: i64,
    v346: u32,
    v347: i32,
    v348: i32,
    v349: i32,
    v35: u32,
    v350: u8,
    v351: u64,
    v352: i8,
    v353: u32,
    v354: i8,
    v355: u32,
    v356: i64,
    v357: u64,
    v358: i64,
    v359: i8,
    v36: i64,
    v360: i128,
    v361: f64,
    v362: f64,
    v363: f64,
    v364: u64,
    v365: u64,
    v366: u64,
    v367: i64,
    v368: i64,
    v369: u64,
    v37: i64,
    v370: i8,
    v371: i8,
    v372: i64,
    v373: i32,
    v374: i64,
    v375: u64,
    v376: i64,
    v377: u64,
    v378: i64,
    v379: f64,
    v38: i64,
    v380: u64,
    v381: i64,
    v382: i64,
    v383: i64,
    v384: i64,
    v385: i64,
    v386: i64,
    v387: i64,
    v388: i64,
    v389: u64,
    v39: i64,
    v390: i64,
    v391: i64,
    v392: i32,
    v393: i64,
    v394: i8,
    v395: i64,
    v396: i64,
    v397: i64,
    v398: i64,
    v399: i64,
    v4: i64,
    v40: i8,
    v400: i64,
    v401: i64,
    v402: u64,
    v403: u64,
    v404: i64,
    v405: i32,
    v406: i8,
    v407: i64,
    v408: i64,
    v409: i64,
    v41: i64,
    v410: u128,
    v411: u64,
    v412: i64,
    v413: i64,
    v414: i64,
    v415: i64,
    v416: i64,
    v417: u64,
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
    v428: u64,
    v429: u64,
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
    v45: u8,
    v450: i128,
    v451: i64,
    v452: i64,
    v453: i64,
    v454: i64,
    v455: i64,
    v456: i64,
    v457: i64,
    v458: u64,
    v459: i64,
    v46: u32,
    v460: i64,
    v461: i64,
    v462: i64,
    v463: i128,
    v464: i64,
    v465: i64,
    v466: i64,
    v467: i64,
    v468: i64,
    v469: u64,
    v47: u32,
    v470: i64,
    v471: i64,
    v472: i64,
    v473: i128,
    v474: i128,
    v475: i128,
    v476: i64,
    v477: bool,
    v478: i64,
    v479: i64,
    v48: i64,
    v480: i64,
    v481: i128,
    v482: i64,
    v483: i64,
    v484: i64,
    v485: i64,
    v486: i64,
    v487: i128,
    v488: i64,
    v489: i64,
    v49: i64,
    v490: i64,
    v491: i64,
    v492: i64,
    v493: i64,
    v494: i64,
    v495: i64,
    v496: i64,
    v497: i64,
    v498: i64,
    v499: i64,
    v5: i64,
    v50: i64,
    v500: i64,
    v501: i64,
    v502: i64,
    v503: i64,
    v504: bool,
    v505: i64,
    v506: i64,
    v507: i64,
    v508: i128,
    v509: i64,
    v51: i64,
    v510: i64,
    v511: i64,
    v512: i64,
    v513: i128,
    v514: i32,
    v515: i64,
    v516: i64,
    v517: i64,
    v518: i64,
    v519: i32,
    v52: i64,
    v520: i64,
    v521: i64,
    v522: i64,
    v523: i32,
    v524: i64,
    v525: i64,
    v526: i64,
    v527: i64,
    v528: i64,
    v529: i32,
    v53: i64,
    v530: i64,
    v531: i64,
    v532: i64,
    v533: i64,
    v534: u64,
    v535: i64,
    v536: i32,
    v537: i32,
    v538: i64,
    v539: i64,
    v54: i64,
    v540: i64,
    v541: i64,
    v542: i64,
    v543: i64,
    v544: i64,
    v545: i64,
    v546: u64,
    v547: i64,
    v548: u64,
    v549: u8,
    v55: i64,
    v550: u64,
    v551: i64,
    v552: i64,
    v553: i64,
    v554: i64,
    v555: i64,
    v556: i64,
    v557: i64,
    v558: u64,
    v559: i8,
    v56: i64,
    v560: i128,
    v561: i128,
    v562: i64,
    v563: i64,
    v564: i64,
    v565: i64,
    v566: i64,
    v567: i64,
    v568: u64,
    v569: i64,
    v57: i128,
    v570: u64,
    v571: i64,
    v572: i64,
    v573: i64,
    v574: i64,
    v575: i64,
    v576: u64,
    v577: i64,
    v578: i128,
    v579: u64,
    v58: bool,
    v580: i128,
    v581: i128,
    v582: i128,
    v583: i128,
    v584: i128,
    v585: i128,
    v586: i128,
    v587: i128,
    v588: i128,
    v589: i128,
    v59: i64,
    v590: i128,
    v591: i128,
    v592: i128,
    v593: i128,
    v594: i64,
    v595: i128,
    v596: i128,
    v597: i128,
    v598: i128,
    v599: i128,
    v6: i64,
    v60: i64,
    v600: i128,
    v601: i128,
    v602: i128,
    v603: i32,
    v604: i128,
    v605: i128,
    v606: i128,
    v607: i128,
    v608: i128,
    v609: i128,
    v61: i64,
    v610: u64,
    v611: i128,
    v612: u64,
    v613: i128,
    v614: i128,
    v615: i128,
    v616: i128,
    v617: i128,
    v618: i128,
    v619: i128,
    v62: i64,
    v620: i128,
    v621: i128,
    v622: i128,
    v623: i128,
    v624: i128,
    v625: i128,
    v626: i128,
    v627: i128,
    v628: i128,
    v629: i128,
    v63: i64,
    v630: i128,
    v631: i128,
    v632: i128,
    v633: i128,
    v634: i128,
    v635: i128,
    v636: i128,
    v637: i128,
    v638: i128,
    v639: i128,
    v64: i64,
    v640: u64,
    v641: i128,
    v643: u64,
    v644: u64,
    v645: u64,
    v646: u64,
    v647: i64,
    v648: i64,
    v649: i64,
    v65: i64,
    v650: u64,
    v651: u64,
    v652: u64,
    v653: u64,
    v654: u64,
    v655: i64,
    v656: i64,
    v657: i64,
    v658: u64,
    v659: u64,
    v66: i64,
    v660: f64,
    v661: i64,
    v662: u64,
    v663: i128,
    v664: i64,
    v665: i64,
    v666: i128,
    v667: i64,
    v668: i64,
    v669: i64,
    v67: i64,
    v670: i128,
    v671: i128,
    v672: f64,
    v673: f64,
    v674: i16,
    v675: i8,
    v676: i64,
    v677: i64,
    v678: i64,
    v679: i128,
    v68: i64,
    v680: i64,
    v681: i64,
    v682: i64,
    v683: i64,
    v684: i64,
    v685: u64,
    v686: i128,
    v687: i32,
    v688: i8,
    v689: i32,
    v69: i64,
    v690: i8,
    v691: i64,
    v692: i64,
    v693: i64,
    v694: i32,
    v695: i16,
    v696: i64,
    v697: i64,
    v698: i64,
    v699: i64,
    v7: i64,
    v70: i64,
    v700: i64,
    v701: i64,
    v702: i64,
    v703: i128,
    v704: i64,
    v705: i64,
    v706: i64,
    v707: i64,
    v708: i64,
    v709: i64,
    v71: i64,
    v710: i32,
    v711: i128,
    v712: i128,
    v713: i128,
    v714: i128,
    v715: u64,
    v716: u64,
    v717: i64,
    v718: i64,
    v719: i64,
    v72: i64,
    v720: i64,
    v721: i64,
    v722: i64,
    v723: i64,
    v724: i64,
    v725: i128,
    v726: i64,
    v727: i64,
    v728: i128,
    v729: i128,
    v73: i64,
    v730: i128,
    v731: i128,
    v732: i128,
    v733: i64,
    v734: i128,
    v735: i128,
    v736: i128,
    v737: i128,
    v738: i128,
    v739: i64,
    v74: i64,
    v742: i128,
    v743: i128,
    v744: i64,
    v745: i128,
    v746: i64,
    v747: i128,
    v748: i64,
    v749: i128,
    v75: i64,
    v750: i64,
    v751: i128,
    v752: i64,
    v753: i128,
    v754: i128,
    v755: i128,
    v756: i64,
    v758: i64,
    v759: i128,
    v76: i64,
    v760: i64,
    v761: i128,
    v762: i64,
    v763: i128,
    v764: i64,
    v765: i128,
    v766: i64,
    v767: i128,
    v768: i64,
    v769: i128,
    v77: i64,
    v770: i64,
    v771: i128,
    v772: i64,
    v773: i128,
    v774: i128,
    v775: i128,
    v776: i64,
    v777: i128,
    v778: i64,
    v779: i128,
    v78: i64,
    v780: i64,
    v781: i128,
    v782: i64,
    v783: i128,
    v784: i64,
    v785: i128,
    v786: i64,
    v787: i128,
    v788: i64,
    v789: i128,
    v79: i64,
    v790: i64,
    v791: i128,
    v792: i64,
    v793: i128,
    v794: i64,
    v795: i128,
    v796: i128,
    v797: i128,
    v798: i128,
    v799: i128,
    v8: i64,
    v80: i64,
    v800: i128,
    v801: i128,
    v802: i128,
    v803: i128,
    v804: i128,
    v805: u64,
    v806: i64,
    v807: u64,
    v808: i64,
    v809: i64,
    v81: i64,
    v810: i64,
    v811: i64,
    v812: i64,
    v813: i64,
    v814: i64,
    v815: i64,
    v816: i64,
    v817: i64,
    v818: u64,
    v819: u64,
    v82: i64,
    v820: i64,
    v821: i64,
    v822: u64,
    v823: i64,
    v824: i64,
    v825: u64,
    v826: i64,
    v827: i64,
    v828: u64,
    v829: i64,
    v83: i64,
    v830: i64,
    v831: i64,
    v832: u64,
    v833: i64,
    v834: i64,
    v835: i64,
    v836: i64,
    v837: i64,
    v838: i64,
    v839: i64,
    v84: i64,
    v840: i64,
    v841: i64,
    v842: i128,
    v843: u64,
    v844: i128,
    v845: i128,
    v846: i128,
    v847: i128,
    v848: i128,
    v849: i128,
    v85: i64,
    v850: i128,
    v851: i128,
    v852: i64,
    v853: i64,
    v854: i64,
    v856: i64,
    v857: i64,
    v858: i128,
    v859: i128,
    v86: i64,
    v860: i128,
    v861: i128,
    v865: i128,
    v866: i64,
    v867: i64,
    v868: i128,
    v869: i64,
    v87: i64,
    v870: i128,
    v871: i64,
    v872: i128,
    v873: i64,
    v874: i128,
    v875: i64,
    v876: i64,
    v877: i64,
    v878: i128,
    v879: i64,
    v88: i64,
    v880: i64,
    v881: i128,
    v882: i64,
    v883: i128,
    v884: i64,
    v885: i128,
    v886: i64,
    v887: i64,
    v888: i128,
    v889: i64,
    v89: i64,
    v890: i64,
    v891: i64,
    v892: i128,
    v893: i128,
    v894: i64,
    v895: i64,
    v896: i64,
    v897: i64,
    v898: i128,
    v9: i64,
    v90: i64,
    v900: i128,
    v901: i64,
    v902: i64,
    v903: i64,
    v904: i128,
    v905: i128,
    v906: i128,
    v907: i128,
    v908: i128,
    v909: i128,
    v91: i64,
    v910: i128,
    v911: i128,
    v912: i128,
    v913: i128,
    v914: i128,
    v915: i128,
    v916: i128,
    v917: i128,
    v918: i128,
    v919: i128,
    v92: i64,
    v920: i128,
    v921: i128,
    v922: i128,
    v923: i128,
    v924: i128,
    v925: i128,
    v927: i128,
    v928: i128,
    v929: i128,
    v93: i64,
    v930: i128,
    v931: i128,
    v932: i128,
    v933: i128,
    v934: i128,
    v935: i128,
    v936: i128,
    v937: i128,
    v938: i128,
    v939: i128,
    v94: i64,
    v940: i128,
    v942: i128,
    v943: i128,
    v944: i128,
    v945: i128,
    v946: i128,
    v947: i128,
    v948: i128,
    v95: i64,
    v950: i128,
    v951: i128,
    v952: i128,
    v953: i128,
    v954: i128,
    v955: i128,
    v956: i128,
    v957: i128,
    v958: i128,
    v959: i128,
    v96: i64,
    v960: i128,
    v961: i64,
    v962: i128,
    v963: i128,
    v964: i128,
    v965: i128,
    v966: i128,
    v967: i128,
    v968: i128,
    v969: i128,
    v97: i64,
    v970: i128,
    v971: i128,
    v972: i128,
    v973: i128,
    v975: i128,
    v976: i64,
    v977: i64,
    v978: i128,
    v979: i64,
    v98: i64,
    v980: i64,
    v982: i64,
    v983: i128,
    v984: i128,
    v985: i128,
    v986: i128,
    v987: i128,
    v988: i64,
    v989: i64,
    v99: i64,
    v990: i64,
    v991: i64,
    v992: i64,
    v993: i64,
    v994: i128,
    v995: i64,
    v996: i128,
    v997: i64,
    v998: i64,
    v999: i64,
    _ret: i64,
}

// split-helper 1/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part0(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_35b2c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // __m256i v740;
            // __m256i v741;
            // __m256i v757;
            // __m256i v855;
            // __m256i v862;
            // __m256i v863;
            // __m256i v864;
            // __m256i v899;
            // __m256i v926;
            // __m256i v941;
            // __m256i v949;
            // __m256i v974;
            // __m256i v981;
            // __m256i v1021;
            // __m256i v1022;
            // __m256i v1052;
            // __m256i v1071;
            // __m256i v1106;
            // __m256i v1471;
            // __m256i v1477;
            // __m256i v1534;
            return Some(1);
        }
        1 => {
            l.v808 = 0_i64;
            return Some(if (l.v808 != (l.v980.wrapping_add(-6656_i64))) { 1 } else { 2 });
        }
        2 => {
            l.v3 = ((l.a1 as i64).wrapping_add(1_i64));
            l.v841 = (l.a1 as i64);
            l.v4 = (((l.a1 as i64).wrapping_add(1_i64)).wrapping_add(688_i64));
            l.v664 = ((l.a1 as i64).wrapping_add(1_i64));
            return Some(if (l.v4 == 0_i64) { 3 } else { 5 });
        }
        3 => {
            l.v692 = (((((l.v692 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            l.v684 = 4657715973212602368_i64;
            l.v18 = (-1_i64 as u64);
            l.v19 = (-1_i64 as u64);
            l.v682 = -1_i64;
            return Some(374);
        }
        4 => {
            return Some(5);
        }
        5 => {
            l.v5 = (((l.a1 as i64).wrapping_add(1_i64)).wrapping_add(680_i64));
            l.v6 = (48_i64.wrapping_mul(l.v4));
            l.v7 = (48_i64.wrapping_mul(l.v4));
            l.v8 = l.v5;
            return Some(6);
        }
        6 => {
            return Some(if (((l.v8.wrapping_add(16_i64)) != 5_i64) || (bcmp(&[(l.v8.wrapping_add(8_i64)), 0_i64, 5_i64]) != 0_i64)) { 7 } else { 11 });
        }
        7 => {
            l.v8 = (l.v8 as i64).wrapping_add(48_i64);
            l.v7 = (l.v7 as i64).wrapping_sub(48_i64);
            return Some(if (l.v7 == 0_i64) { 8 } else { 10 });
        }
        8 => {
            return Some(12);
        }
        9 => {
            return Some(10);
        }
        10 => {
            return Some(6);
        }
        11 => {
            let _ = sub_35b2c0(&[0_i64, (l.v8.wrapping_add(32_i64)), (l.v8.wrapping_add(40_i64))]);
            return Some(12);
        }
        12 => {
            l.v9 = l.v6;
            l.v10 = l.v5;
            return Some(13);
        }
        13 => {
            return Some(if (((l.v10.wrapping_add(16_i64)) == 6_i64) && (bcmp(&[(l.v10.wrapping_add(8_i64)), 0_i64, 6_i64]) == 0_i64)) { 14 } else { 28 });
        }
        14 => {
            let _ = (0_i64, (l.v10.wrapping_add(40_i64)));
            return Some(if (0_i64 < 0_i64) { 15 } else { 17 });
        }
        15 => {
            return Some(999);
        }
        16 => {
            return Some(17);
        }
        17 => {
            l.v682 = -1_i64;
            return Some(if (0_i64 == 0_i64) { 18 } else { 20 });
        }
        18 => {
            return Some(30);
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v12 = (l.v10.wrapping_add(32_i64));
            l.v13 = malloc(&[0_i64]);
            return Some(if (l.v13 != 0_i64) { 21 } else { 26 });
        }
        21 => {
            l.v14 = l.v13;
            let _ = memcpy(&[l.v13, l.v12, 0_i64]);
            l.v683 = 0_i64;
            l.v709 = l.v14;
            return Some(if ((0_i64 < 7_i64) || (bcmp(&[0_i64, l.v14, 7_i64]) != 0_i64)) { 22 } else { 23 });
        }
        22 => {
            l.v682 = 0_i64;
            return Some(24);
        }
        23 => {
            let _ = free(&[l.v14]);
            return Some(24);
        }
        24 => {
            return Some(30);
        }
        25 => {
            return Some(26);
        }
        26 => {
            return Some(1368);
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.v10 = (l.v10 as i64).wrapping_add(48_i64);
            l.v9 = (l.v9 as i64).wrapping_sub(48_i64);
            return Some(if (l.v9 != 0_i64) { 13 } else { 29 });
        }
        29 => {
            l.v682 = -1_i64;
            return Some(30);
        }
        30 => {
            l.v15 = l.v6;
            l.v16 = l.v5;
            return Some(31);
        }
        31 => {
            return Some(if (((l.v16.wrapping_add(16_i64)) != 10_i64) || (bcmp(&[(l.v16.wrapping_add(8_i64)), 0_i64, 10_i64]) != 0_i64)) { 32 } else { 36 });
        }
        32 => {
            l.v16 = (l.v16 as i64).wrapping_add(48_i64);
            l.v15 = (l.v15 as i64).wrapping_sub(48_i64);
            return Some(if (l.v15 == 0_i64) { 33 } else { 35 });
        }
        33 => {
            return Some(59);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(31);
        }
        36 => {
            let _ = ((l.a1 as i64), (l.v16.wrapping_add(40_i64)));
            return Some(if ((l.a1 as i64) < 0_i64) { 37 } else { 39 });
        }
        37 => {
            return Some(999);
        }
        38 => {
            return Some(39);
        }
        39 => {
            return Some(if ((l.a1 as i64) != 0_i64) { 40 } else { 58 });
        }
        _ => None,
    }
}

// split-helper 2/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part1(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    match pc {
        40 => {
            l.v701 = (l.v16.wrapping_add(40_i64));
            l.v17 = malloc(&[(l.a1 as i64)]);
            return Some(if (l.v17 != 0_i64) { 41 } else { 43 });
        }
        41 => {
            l.v708 = l.v17;
            let _ = free(&[l.v17]);
            return Some(59);
        }
        42 => {
            return Some(43);
        }
        43 => {
            return Some(44);
        }
        44 => {
            let _ = sub_16c973(&[1_i64, l.v701]);
            return Some(45);
        }
        45 => {
            let _ = sub_16c973(&[1_i64, 36_i64]);
            return Some(46);
        }
        46 => {
            let _ = sub_16c973(&[1_i64, 15_i64]);
            return Some(47);
        }
        47 => {
            let _ = sub_16c973(&[1_i64, l.v700]);
            return Some(48);
        }
        48 => {
            let _ = sub_16c973(&[1_i64, l.v698]);
            return Some(49);
        }
        49 => {
            let _ = sub_16c973(&[1_i64, l.v697]);
            return Some(50);
        }
        50 => {
            let _ = sub_16c973(&[1_i64, l.v696]);
            return Some(51);
        }
        51 => {
            let _ = sub_16c973(&[1_i64, l.v724]);
            return Some(52);
        }
        52 => {
            let _ = sub_16c973(&[1_i64, l.v723]);
            return Some(53);
        }
        53 => {
            let _ = sub_16c973(&[8_i64, 256_i64]);
            return Some(54);
        }
        54 => {
            let _ = sub_16c973(&[1_i64, l.v722]);
            return Some(55);
        }
        55 => {
            let _ = sub_16c973(&[1_i64, l.v721]);
            return Some(56);
        }
        56 => {
            let _ = sub_16c973(&[8_i64, 2304_i64]);
            return Some(2018);
        }
        57 => {
            return Some(58);
        }
        58 => {
            return Some(59);
        }
        59 => {
            l.v60 = l.v6;
            l.v61 = l.v5;
            return Some(60);
        }
        60 => {
            return Some(if (((l.v61.wrapping_add(16_i64)) != 6_i64) || (bcmp(&[(l.v61.wrapping_add(8_i64)), 0_i64, 6_i64]) != 0_i64)) { 61 } else { 65 });
        }
        61 => {
            l.v61 = (l.v61 as i64).wrapping_add(48_i64);
            l.v60 = (l.v60 as i64).wrapping_sub(48_i64);
            return Some(if (l.v60 == 0_i64) { 62 } else { 64 });
        }
        62 => {
            l.v62 = l.v6;
            l.v63 = l.v5;
            return Some(69);
        }
        63 => {
            return Some(64);
        }
        64 => {
            return Some(60);
        }
        65 => {
            l.v62 = l.v6;
            l.v63 = l.v5;
            return Some(if ((l.v61.wrapping_add(40_i64)) < 0_i64) { 66 } else { 68 });
        }
        66 => {
            return Some(999);
        }
        67 => {
            return Some(68);
        }
        68 => {
            return Some(69);
        }
        69 => {
            return Some(70);
        }
        70 => {
            return Some(if true { 71 } else { 80 });
        }
        71 => {
            return Some(if ((l.v63.wrapping_add(2_i64)) == 8_i64) { 72 } else { 76 });
        }
        72 => {
            l.v11 = (l.v63.wrapping_add(1_i64));
            let _ = (((l.a1 as i64).wrapping_add(1_i64)), 8391172887451361639_i64);
            return Some(if (l.v11 == 8391172887451361639_i64) { 73 } else { 75 });
        }
        73 => {
            return Some(80);
        }
        74 => {
            return Some(75);
        }
        75 => {
            return Some(76);
        }
        76 => {
            l.v63 = (l.v63 as i64).wrapping_add(6_i64);
            l.v62 = (l.v62 as i64).wrapping_sub(48_i64);
            return Some(if (l.v62 == 0_i64) { 77 } else { 79 });
        }
        77 => {
            l.v64 = l.v6;
            l.v65 = l.v5;
            return Some(84);
        }
        78 => {
            return Some(79);
        }
        79 => {
            return Some(70);
        }
        _ => None,
    }
}

// split-helper 3/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part2(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v64 = l.v6;
            l.v65 = l.v5;
            return Some(if ((l.v63.wrapping_add(5_i64)) < 0_i64) { 81 } else { 83 });
        }
        81 => {
            return Some(999);
        }
        82 => {
            return Some(83);
        }
        83 => {
            return Some(84);
        }
        84 => {
            return Some(85);
        }
        85 => {
            return Some(if (((l.v65.wrapping_add(16_i64)) != 3_i64) || (bcmp(&[(l.v65.wrapping_add(8_i64)), 0_i64, 3_i64]) != 0_i64)) { 86 } else { 90 });
        }
        86 => {
            l.v65 = (l.v65 as i64).wrapping_add(48_i64);
            l.v64 = (l.v64 as i64).wrapping_sub(48_i64);
            return Some(if (l.v64 == 0_i64) { 87 } else { 89 });
        }
        87 => {
            return Some(99);
        }
        88 => {
            return Some(89);
        }
        89 => {
            return Some(85);
        }
        90 => {
            let _ = ((l.a1 as i64), (l.v65.wrapping_add(40_i64)));
            return Some(if ((l.a1 as i64) < 0_i64) { 91 } else { 93 });
        }
        91 => {
            return Some(999);
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(if ((l.a1 as i64) != 0_i64) { 94 } else { 98 });
        }
        94 => {
            l.v700 = (l.v65.wrapping_add(40_i64));
            l.v66 = malloc(&[(l.a1 as i64)]);
            return Some(if (l.v66 == 0_i64) { 95 } else { 97 });
        }
        95 => {
            return Some(47);
        }
        96 => {
            return Some(97);
        }
        97 => {
            l.v707 = l.v66;
            let _ = free(&[l.v66]);
            return Some(98);
        }
        98 => {
            return Some(99);
        }
        99 => {
            l.v67 = l.v6;
            l.v68 = l.v5;
            return Some(100);
        }
        100 => {
            return Some(if (((l.v68.wrapping_add(16_i64)) != 5_i64) || (bcmp(&[(l.v68.wrapping_add(8_i64)), 0_i64, 5_i64]) != 0_i64)) { 101 } else { 105 });
        }
        101 => {
            l.v68 = (l.v68 as i64).wrapping_add(48_i64);
            l.v67 = (l.v67 as i64).wrapping_sub(48_i64);
            return Some(if (l.v67 == 0_i64) { 102 } else { 104 });
        }
        102 => {
            return Some(114);
        }
        103 => {
            return Some(104);
        }
        104 => {
            return Some(100);
        }
        105 => {
            let _ = ((l.a1 as i64), (l.v68.wrapping_add(40_i64)));
            return Some(if ((l.a1 as i64) < 0_i64) { 106 } else { 108 });
        }
        106 => {
            return Some(999);
        }
        107 => {
            return Some(108);
        }
        108 => {
            return Some(if ((l.a1 as i64) != 0_i64) { 109 } else { 113 });
        }
        109 => {
            l.v698 = (l.v68.wrapping_add(40_i64));
            l.v69 = malloc(&[(l.a1 as i64)]);
            return Some(if (l.v69 == 0_i64) { 110 } else { 112 });
        }
        110 => {
            return Some(48);
        }
        111 => {
            return Some(112);
        }
        112 => {
            l.v706 = l.v69;
            let _ = free(&[l.v69]);
            return Some(113);
        }
        113 => {
            return Some(114);
        }
        114 => {
            l.v684 = 4657715973212602368_i64;
            l.v70 = l.v6;
            l.v71 = l.v5;
            return Some(115);
        }
        115 => {
            return Some(if (((l.v71.wrapping_add(16_i64)) != 4_i64) || ((l.v71.wrapping_add(8_i64)) != 1953063287_i64)) { 116 } else { 120 });
        }
        116 => {
            l.v71 = (l.v71 as i64).wrapping_add(48_i64);
            l.v70 = (l.v70 as i64).wrapping_sub(48_i64);
            return Some(if (l.v70 == 0_i64) { 117 } else { 119 });
        }
        117 => {
            return Some(124);
        }
        118 => {
            return Some(119);
        }
        119 => {
            return Some(115);
        }
        _ => None,
    }
}

// split-helper 4/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part3(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_35b2c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            let _ = sub_35b2c0(&[0_i64, (l.v71.wrapping_add(32_i64)), (l.v71.wrapping_add(40_i64))]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 121 } else { 122 });
        }
        121 => {
            l.v72 = 4657715973212602368_i64;
            return Some(123);
        }
        122 => {
            l.v72 = (0_i64.wrapping_add(1_i64));
            return Some(123);
        }
        123 => {
            l.v684 = l.v72;
            return Some(124);
        }
        124 => {
            l.v73 = l.v6;
            l.v74 = l.v5;
            return Some(125);
        }
        125 => {
            return Some(if (((l.v74.wrapping_add(16_i64)) != 12_i64) || (bcmp(&[(l.v74.wrapping_add(8_i64)), 0_i64, 12_i64]) != 0_i64)) { 126 } else { 130 });
        }
        126 => {
            l.v74 = (l.v74 as i64).wrapping_add(48_i64);
            l.v73 = (l.v73 as i64).wrapping_sub(48_i64);
            return Some(if (l.v73 == 0_i64) { 127 } else { 129 });
        }
        127 => {
            return Some(139);
        }
        128 => {
            return Some(129);
        }
        129 => {
            return Some(125);
        }
        130 => {
            let _ = ((l.a1 as i64), (l.v74.wrapping_add(40_i64)));
            return Some(if ((l.a1 as i64) < 0_i64) { 131 } else { 133 });
        }
        131 => {
            return Some(999);
        }
        132 => {
            return Some(133);
        }
        133 => {
            return Some(if ((l.a1 as i64) != 0_i64) { 134 } else { 138 });
        }
        134 => {
            l.v697 = (l.v74.wrapping_add(40_i64));
            l.v75 = malloc(&[(l.a1 as i64)]);
            return Some(if (l.v75 == 0_i64) { 135 } else { 137 });
        }
        135 => {
            return Some(49);
        }
        136 => {
            return Some(137);
        }
        137 => {
            l.v705 = l.v75;
            let _ = free(&[l.v75]);
            return Some(138);
        }
        138 => {
            return Some(139);
        }
        139 => {
            l.v76 = l.v6;
            l.v77 = l.v5;
            return Some(140);
        }
        140 => {
            return Some(if true { 141 } else { 150 });
        }
        141 => {
            return Some(if ((l.v77.wrapping_add(2_i64)) == 8_i64) { 142 } else { 146 });
        }
        142 => {
            let _ = (((l.a1 as i64).wrapping_add(1_i64)), (l.v77.wrapping_add(1_i64)));
            return Some(if (((l.a1 as i64).wrapping_add(1_i64)) == 7310575247640850547_i64) { 143 } else { 145 });
        }
        143 => {
            return Some(150);
        }
        144 => {
            return Some(145);
        }
        145 => {
            return Some(146);
        }
        146 => {
            l.v77 = (l.v77 as i64).wrapping_add(6_i64);
            l.v76 = (l.v76 as i64).wrapping_sub(48_i64);
            return Some(if (l.v76 == 0_i64) { 147 } else { 149 });
        }
        147 => {
            l.v678 = -1_i64;
            return Some(160);
        }
        148 => {
            return Some(149);
        }
        149 => {
            return Some(140);
        }
        150 => {
            l.v11 = (l.v77.wrapping_add(5_i64));
            l.v678 = l.v11;
            return Some(if (l.v11 < 0_i64) { 151 } else { 153 });
        }
        151 => {
            return Some(999);
        }
        152 => {
            return Some(153);
        }
        153 => {
            return Some(if (l.v11 == 0_i64) { 154 } else { 156 });
        }
        154 => {
            l.v699 = (0_i64.wrapping_add(1_i64));
            l.v678 = 0_i64;
            return Some(160);
        }
        155 => {
            return Some(156);
        }
        156 => {
            l.v78 = (l.v77.wrapping_add(4_i64));
            let _ = (0_i64, l.v678);
            l.v79 = sub_308640(&[l.v678, 1_i64]);
            return Some(if (l.v79 == 0_i64) { 157 } else { 159 });
        }
        157 => {
            return Some(175);
        }
        158 => {
            return Some(159);
        }
        159 => {
            l.v699 = l.v79;
            let _ = memcpy(&[l.v79, l.v78, l.v678]);
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part4(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v80 = l.v6;
            l.v81 = l.v5;
            return Some(161);
        }
        161 => {
            return Some(if (((l.v81.wrapping_add(16_i64)) != 5_i64) || (bcmp(&[(l.v81.wrapping_add(8_i64)), 0_i64, 5_i64]) != 0_i64)) { 162 } else { 166 });
        }
        162 => {
            l.v81 = (l.v81 as i64).wrapping_add(48_i64);
            l.v80 = (l.v80 as i64).wrapping_sub(48_i64);
            return Some(if (l.v80 == 0_i64) { 163 } else { 165 });
        }
        163 => {
            return Some(171);
        }
        164 => {
            return Some(165);
        }
        165 => {
            return Some(161);
        }
        166 => {
            l.v82 = (l.v81.wrapping_add(40_i64));
            l.v677 = l.v82;
            return Some(if (l.v82 < 0_i64) { 167 } else { 169 });
        }
        167 => {
            return Some(999);
        }
        168 => {
            return Some(169);
        }
        169 => {
            return Some(if (l.v82 == 0_i64) { 170 } else { 173 });
        }
        170 => {
            return Some(171);
        }
        171 => {
            l.v677 = -1_i64;
            return Some(178);
        }
        172 => {
            return Some(173);
        }
        173 => {
            l.v83 = (l.v81.wrapping_add(32_i64));
            let _ = (0_i64, l.v677);
            l.v84 = sub_308640(&[l.v677, 1_i64]);
            return Some(if (l.v84 == 0_i64) { 174 } else { 177 });
        }
        174 => {
            return Some(175);
        }
        175 => {
            let _ = sub_16c973(&[1_i64, 0_i64]);
            return Some(1144);
        }
        176 => {
            return Some(177);
        }
        177 => {
            l.v704 = l.v84;
            let _ = memcpy(&[l.v84, l.v83, l.v677]);
            return Some(178);
        }
        178 => {
            l.v85 = l.v6;
            l.v86 = l.v5;
            return Some(179);
        }
        179 => {
            return Some(if (((l.v86.wrapping_add(16_i64)) != 7_i64) || (bcmp(&[(l.v86.wrapping_add(8_i64)), 0_i64, 7_i64]) != 0_i64)) { 180 } else { 184 });
        }
        180 => {
            l.v86 = (l.v86 as i64).wrapping_add(48_i64);
            l.v85 = (l.v85 as i64).wrapping_sub(48_i64);
            return Some(if (l.v85 == 0_i64) { 181 } else { 183 });
        }
        181 => {
            return Some(193);
        }
        182 => {
            return Some(183);
        }
        183 => {
            return Some(179);
        }
        184 => {
            let _ = ((l.a1 as i64), (l.v86.wrapping_add(40_i64)));
            return Some(if ((l.a1 as i64) < 0_i64) { 185 } else { 187 });
        }
        185 => {
            return Some(999);
        }
        186 => {
            return Some(187);
        }
        187 => {
            return Some(if ((l.a1 as i64) != 0_i64) { 188 } else { 192 });
        }
        188 => {
            l.v696 = (l.v86.wrapping_add(40_i64));
            l.v87 = sub_308640(&[(l.a1 as i64), 1_i64]);
            return Some(if (l.v87 == 0_i64) { 189 } else { 191 });
        }
        189 => {
            return Some(50);
        }
        190 => {
            return Some(191);
        }
        191 => {
            l.v840 = l.v87;
            let _ = free(&[l.v87]);
            return Some(192);
        }
        192 => {
            return Some(193);
        }
        193 => {
            l.v11 = l.v6;
            l.v88 = l.v5;
            return Some(194);
        }
        194 => {
            return Some(if true { 195 } else { 204 });
        }
        195 => {
            return Some(if ((l.v88.wrapping_add(2_i64)) == 8_i64) { 196 } else { 200 });
        }
        196 => {
            let _ = (((l.a1 as i64).wrapping_add(1_i64)), (l.v88.wrapping_add(1_i64)));
            return Some(if (((l.a1 as i64).wrapping_add(1_i64)) == 8245937412991248740_i64) { 197 } else { 199 });
        }
        197 => {
            return Some(204);
        }
        198 => {
            return Some(199);
        }
        199 => {
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part5(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            l.v88 = (l.v88 as i64).wrapping_add(6_i64);
            l.v11 = (l.v11 as i64).wrapping_sub(48_i64);
            return Some(if (l.v11 == 0_i64) { 201 } else { 203 });
        }
        201 => {
            return Some(213);
        }
        202 => {
            return Some(203);
        }
        203 => {
            return Some(194);
        }
        204 => {
            let _ = ((l.a1 as i64), (l.v88.wrapping_add(5_i64)));
            return Some(if ((l.a1 as i64) < 0_i64) { 205 } else { 207 });
        }
        205 => {
            return Some(999);
        }
        206 => {
            return Some(207);
        }
        207 => {
            return Some(if ((l.a1 as i64) != 0_i64) { 208 } else { 212 });
        }
        208 => {
            l.v724 = (l.v88.wrapping_add(5_i64));
            l.v89 = sub_308640(&[(l.a1 as i64), 1_i64]);
            return Some(if (l.v89 == 0_i64) { 209 } else { 211 });
        }
        209 => {
            return Some(51);
        }
        210 => {
            return Some(211);
        }
        211 => {
            l.v839 = l.v89;
            let _ = free(&[l.v89]);
            return Some(212);
        }
        212 => {
            return Some(213);
        }
        213 => {
            l.v90 = l.v6;
            l.v91 = l.v5;
            return Some(214);
        }
        214 => {
            return Some(if true { 215 } else { 224 });
        }
        215 => {
            return Some(if ((l.v91.wrapping_add(2_i64)) == 2_i64) { 216 } else { 220 });
        }
        216 => {
            l.v11 = (l.v91.wrapping_add(1_i64));
            return Some(if (l.v11 == 28013_i64) { 217 } else { 219 });
        }
        217 => {
            return Some(224);
        }
        218 => {
            return Some(219);
        }
        219 => {
            return Some(220);
        }
        220 => {
            l.v91 = (l.v91 as i64).wrapping_add(6_i64);
            l.v90 = (l.v90 as i64).wrapping_sub(48_i64);
            return Some(if (l.v90 == 0_i64) { 221 } else { 223 });
        }
        221 => {
            return Some(233);
        }
        222 => {
            return Some(223);
        }
        223 => {
            return Some(214);
        }
        224 => {
            let _ = ((l.a1 as i64), (l.v91.wrapping_add(5_i64)));
            return Some(if ((l.a1 as i64) < 0_i64) { 225 } else { 227 });
        }
        225 => {
            return Some(999);
        }
        226 => {
            return Some(227);
        }
        227 => {
            return Some(if ((l.a1 as i64) != 0_i64) { 228 } else { 232 });
        }
        228 => {
            l.v723 = (l.v91.wrapping_add(5_i64));
            l.v92 = sub_308640(&[(l.a1 as i64), 1_i64]);
            return Some(if (l.v92 == 0_i64) { 229 } else { 231 });
        }
        229 => {
            return Some(52);
        }
        230 => {
            return Some(231);
        }
        231 => {
            l.v838 = l.v92;
            let _ = free(&[l.v92]);
            return Some(232);
        }
        232 => {
            return Some(233);
        }
        233 => {
            l.v93 = l.v6;
            l.v94 = l.v5;
            return Some(234);
        }
        234 => {
            return Some(if (((l.v94.wrapping_add(16_i64)) != 3_i64) || (bcmp(&[(l.v94.wrapping_add(8_i64)), 0_i64, 3_i64]) != 0_i64)) { 235 } else { 239 });
        }
        235 => {
            l.v94 = (l.v94 as i64).wrapping_add(48_i64);
            l.v93 = (l.v93 as i64).wrapping_sub(48_i64);
            return Some(if (l.v93 == 0_i64) { 236 } else { 238 });
        }
        236 => {
            return Some(248);
        }
        237 => {
            return Some(238);
        }
        238 => {
            return Some(234);
        }
        239 => {
            let _ = ((l.a1 as i64), (l.v94.wrapping_add(40_i64)));
            return Some(if ((l.a1 as i64) < 0_i64) { 240 } else { 242 });
        }
        _ => None,
    }
}

// split-helper 7/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part6(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(999);
        }
        241 => {
            return Some(242);
        }
        242 => {
            return Some(if ((l.a1 as i64) != 0_i64) { 243 } else { 247 });
        }
        243 => {
            l.v722 = (l.v94.wrapping_add(40_i64));
            l.v95 = sub_308640(&[(l.a1 as i64), 1_i64]);
            return Some(if (l.v95 == 0_i64) { 244 } else { 246 });
        }
        244 => {
            return Some(54);
        }
        245 => {
            return Some(246);
        }
        246 => {
            l.v837 = l.v95;
            let _ = free(&[l.v95]);
            return Some(247);
        }
        247 => {
            return Some(248);
        }
        248 => {
            l.v96 = l.v6;
            l.v97 = l.v5;
            return Some(249);
        }
        249 => {
            return Some(if true { 250 } else { 259 });
        }
        250 => {
            return Some(if ((l.v97.wrapping_add(2_i64)) == 4_i64) { 251 } else { 255 });
        }
        251 => {
            l.v11 = (l.v97.wrapping_add(1_i64));
            return Some(if (l.v11 == 1768972647_i64) { 252 } else { 254 });
        }
        252 => {
            return Some(259);
        }
        253 => {
            return Some(254);
        }
        254 => {
            return Some(255);
        }
        255 => {
            l.v97 = (l.v97 as i64).wrapping_add(6_i64);
            l.v96 = (l.v96 as i64).wrapping_sub(48_i64);
            return Some(if (l.v96 == 0_i64) { 256 } else { 258 });
        }
        256 => {
            return Some(268);
        }
        257 => {
            return Some(258);
        }
        258 => {
            return Some(249);
        }
        259 => {
            let _ = ((l.a1 as i64), (l.v97.wrapping_add(5_i64)));
            return Some(if ((l.a1 as i64) < 0_i64) { 260 } else { 262 });
        }
        260 => {
            return Some(999);
        }
        261 => {
            return Some(262);
        }
        262 => {
            return Some(if ((l.a1 as i64) != 0_i64) { 263 } else { 267 });
        }
        263 => {
            l.v721 = (l.v97.wrapping_add(5_i64));
            l.v98 = sub_308640(&[(l.a1 as i64), 1_i64]);
            return Some(if (l.v98 == 0_i64) { 264 } else { 266 });
        }
        264 => {
            return Some(55);
        }
        265 => {
            return Some(266);
        }
        266 => {
            l.v836 = l.v98;
            let _ = free(&[l.v98]);
            return Some(267);
        }
        267 => {
            return Some(268);
        }
        268 => {
            l.v99 = l.v6;
            l.v100 = l.v5;
            return Some(269);
        }
        269 => {
            return Some(if (((l.v100.wrapping_add(16_i64)) != 3_i64) || (bcmp(&[(l.v100.wrapping_add(8_i64)), 0_i64, 3_i64]) != 0_i64)) { 270 } else { 274 });
        }
        270 => {
            l.v100 = (l.v100 as i64).wrapping_add(48_i64);
            l.v99 = (l.v99 as i64).wrapping_sub(48_i64);
            return Some(if (l.v99 == 0_i64) { 271 } else { 273 });
        }
        271 => {
            return Some(283);
        }
        272 => {
            return Some(273);
        }
        273 => {
            return Some(269);
        }
        274 => {
            let _ = ((l.a1 as i64), (l.v100.wrapping_add(40_i64)));
            return Some(if ((l.a1 as i64) < 0_i64) { 275 } else { 277 });
        }
        275 => {
            return Some(999);
        }
        276 => {
            return Some(277);
        }
        277 => {
            return Some(if ((l.a1 as i64) != 0_i64) { 278 } else { 282 });
        }
        278 => {
            l.v720 = (l.v100.wrapping_add(40_i64));
            l.v101 = sub_308640(&[(l.a1 as i64), 1_i64]);
            return Some(if (l.v101 == 0_i64) { 279 } else { 281 });
        }
        279 => {
            return Some(2019);
        }
        _ => None,
    }
}

// split-helper 8/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part7(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(281);
        }
        281 => {
            l.v835 = l.v101;
            let _ = free(&[l.v101]);
            return Some(282);
        }
        282 => {
            return Some(283);
        }
        283 => {
            l.v102 = 0_i64;
            return Some(284);
        }
        284 => {
            return Some(if (((l.v5.wrapping_add((l.v102.wrapping_add(16_i64)))) == 6_i64) && (bcmp(&[(l.v5.wrapping_add((l.v102.wrapping_add(8_i64)))), 0_i64, 6_i64]) == 0_i64)) { 285 } else { 287 });
        }
        285 => {
            l.v692 = (((((l.v692 as i64) >> 32) << 32) | ((1_i64 as u32) as i64)));
            return Some(289);
        }
        286 => {
            return Some(287);
        }
        287 => {
            l.v102 = (l.v102 as i64).wrapping_add(48_i64);
            return Some(if (l.v6 != l.v102) { 284 } else { 288 });
        }
        288 => {
            l.v692 = (((((l.v692 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(289);
        }
        289 => {
            l.v103 = l.v6;
            l.v104 = l.v5;
            return Some(290);
        }
        290 => {
            return Some(if (((l.v104.wrapping_add(16_i64)) != 10_i64) || (bcmp(&[(l.v104.wrapping_add(8_i64)), 0_i64, 10_i64]) != 0_i64)) { 291 } else { 295 });
        }
        291 => {
            l.v104 = (l.v104 as i64).wrapping_add(48_i64);
            l.v103 = (l.v103 as i64).wrapping_sub(48_i64);
            return Some(if (l.v103 == 0_i64) { 292 } else { 294 });
        }
        292 => {
            return Some(304);
        }
        293 => {
            return Some(294);
        }
        294 => {
            return Some(290);
        }
        295 => {
            let _ = ((l.a1 as i64), (l.v104.wrapping_add(40_i64)));
            return Some(if ((l.a1 as i64) < 0_i64) { 296 } else { 298 });
        }
        296 => {
            return Some(999);
        }
        297 => {
            return Some(298);
        }
        298 => {
            return Some(if ((l.a1 as i64) != 0_i64) { 299 } else { 303 });
        }
        299 => {
            l.v719 = (l.v104.wrapping_add(40_i64));
            l.v105 = sub_308640(&[(l.a1 as i64), 1_i64]);
            return Some(if (l.v105 == 0_i64) { 300 } else { 302 });
        }
        300 => {
            return Some(2020);
        }
        301 => {
            return Some(302);
        }
        302 => {
            l.v834 = l.v105;
            let _ = free(&[l.v105]);
            return Some(303);
        }
        303 => {
            return Some(304);
        }
        304 => {
            l.v106 = l.v6;
            l.v107 = l.v5;
            return Some(305);
        }
        305 => {
            return Some(if true { 306 } else { 315 });
        }
        306 => {
            return Some(if ((l.v107.wrapping_add(2_i64)) == 4_i64) { 307 } else { 311 });
        }
        307 => {
            l.v11 = (l.v107.wrapping_add(1_i64));
            return Some(if (l.v11 == 1936159329_i64) { 308 } else { 310 });
        }
        308 => {
            return Some(315);
        }
        309 => {
            return Some(310);
        }
        310 => {
            return Some(311);
        }
        311 => {
            l.v107 = (l.v107 as i64).wrapping_add(6_i64);
            l.v106 = (l.v106 as i64).wrapping_sub(48_i64);
            return Some(if (l.v106 == 0_i64) { 312 } else { 314 });
        }
        312 => {
            return Some(324);
        }
        313 => {
            return Some(314);
        }
        314 => {
            return Some(305);
        }
        315 => {
            let _ = ((l.a1 as i64), (l.v107.wrapping_add(5_i64)));
            return Some(if ((l.a1 as i64) < 0_i64) { 316 } else { 318 });
        }
        316 => {
            return Some(999);
        }
        317 => {
            return Some(318);
        }
        318 => {
            return Some(if ((l.a1 as i64) != 0_i64) { 319 } else { 323 });
        }
        319 => {
            l.v718 = (l.v107.wrapping_add(5_i64));
            l.v108 = sub_308640(&[(l.a1 as i64), 1_i64]);
            return Some(if (l.v108 == 0_i64) { 320 } else { 322 });
        }
        _ => None,
    }
}

// split-helper 9/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part8(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(1625);
        }
        321 => {
            return Some(322);
        }
        322 => {
            l.v833 = l.v108;
            let _ = free(&[l.v108]);
            return Some(323);
        }
        323 => {
            return Some(324);
        }
        324 => {
            let _ = (0_i64, l.v6);
            let _ = (0_i64, l.v5);
            return Some(325);
        }
        325 => {
            return Some(if (((0_i64.wrapping_add(16_i64)) != 3_i64) || (bcmp(&[(0_i64.wrapping_add(8_i64)), ("mapunit variantnewtype varianttuple variantstruct varianta nonzero u32u32u64usizef32f64a booleanone of .0uuu\" \"uuuuubtnufruuuuuuuuuuuuuuuuuu".as_ptr() as i64), 3_i64]) != 0_i64)) { 326 } else { 330 });
        }
        326 => {
            let _ = (0_i64, 48_i64);
            let _ = (0_i64, 48_i64);
            return Some(if (0_i64 == 0_i64) { 327 } else { 329 });
        }
        327 => {
            l.v109 = l.v6;
            l.v110 = l.v5;
            l.v19 = (l.v678 as u64);
            return Some(334);
        }
        328 => {
            return Some(329);
        }
        329 => {
            return Some(325);
        }
        330 => {
            l.v109 = l.v6;
            l.v110 = l.v5;
            l.v19 = (l.v678 as u64);
            return Some(if ((0_i64.wrapping_add(40_i64)) < 0_i64) { 331 } else { 333 });
        }
        331 => {
            return Some(999);
        }
        332 => {
            return Some(333);
        }
        333 => {
            return Some(334);
        }
        334 => {
            return Some(335);
        }
        335 => {
            return Some(if true { 336 } else { 345 });
        }
        336 => {
            return Some(if ((l.v110.wrapping_add(2_i64)) == 4_i64) { 337 } else { 341 });
        }
        337 => {
            l.v11 = (l.v110.wrapping_add(1_i64));
            return Some(if (l.v11 == 1701080941_i64) { 338 } else { 340 });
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
            l.v110 = (l.v110 as i64).wrapping_add(6_i64);
            l.v109 = (l.v109 as i64).wrapping_sub(48_i64);
            return Some(if (l.v109 == 0_i64) { 342 } else { 344 });
        }
        342 => {
            l.v112 = l.v6;
            l.v113 = l.v5;
            return Some(349);
        }
        343 => {
            return Some(344);
        }
        344 => {
            return Some(335);
        }
        345 => {
            l.v111 = ((if ((l.v110.wrapping_add(5_i64)) < 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v112 = l.v6;
            l.v113 = l.v5;
            return Some(if ((l.v111 as i64) != 0_i64) { 346 } else { 348 });
        }
        346 => {
            return Some(999);
        }
        347 => {
            return Some(348);
        }
        348 => {
            return Some(349);
        }
        349 => {
            return Some(350);
        }
        350 => {
            return Some(if true { 351 } else { 360 });
        }
        351 => {
            return Some(if ((l.v113.wrapping_add(2_i64)) == 4_i64) { 352 } else { 356 });
        }
        352 => {
            l.v11 = (l.v113.wrapping_add(1_i64));
            return Some(if (l.v11 == 1937010530_i64) { 353 } else { 355 });
        }
        353 => {
            return Some(360);
        }
        354 => {
            return Some(355);
        }
        355 => {
            return Some(356);
        }
        356 => {
            l.v113 = (l.v113 as i64).wrapping_add(6_i64);
            l.v112 = (l.v112 as i64).wrapping_sub(48_i64);
            return Some(if (l.v112 == 0_i64) { 357 } else { 359 });
        }
        357 => {
            return Some(364);
        }
        358 => {
            return Some(359);
        }
        359 => {
            return Some(350);
        }
        _ => None,
    }
}

// split-helper 10/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part9(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            return Some(if ((l.v113.wrapping_add(5_i64)) < 0_i64) { 361 } else { 363 });
        }
        361 => {
            return Some(999);
        }
        362 => {
            return Some(363);
        }
        363 => {
            return Some(364);
        }
        364 => {
            return Some(365);
        }
        365 => {
            return Some(if (((l.v5.wrapping_add(16_i64)) != 8_i64) || ((l.v5.wrapping_add(8_i64)) != 7812735363800395618_i64)) { 366 } else { 370 });
        }
        366 => {
            l.v5 = (l.v5 as i64).wrapping_add(48_i64);
            l.v6 = (l.v6 as i64).wrapping_sub(48_i64);
            return Some(if (l.v6 == 0_i64) { 367 } else { 369 });
        }
        367 => {
            l.v18 = (l.v677 as u64);
            l.v3 = l.v664;
            return Some(374);
        }
        368 => {
            return Some(369);
        }
        369 => {
            return Some(365);
        }
        370 => {
            l.v18 = (l.v677 as u64);
            l.v3 = l.v664;
            return Some(if ((l.v5.wrapping_add(40_i64)) < 0_i64) { 371 } else { 373 });
        }
        371 => {
            return Some(999);
        }
        372 => {
            return Some(373);
        }
        373 => {
            return Some(374);
        }
        374 => {
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1073741823_i64, 0_i64]) != 0_i64) { 375 } else { 376 });
        }
        375 => {
            let _ = sub_225110(&[0_i64]);
            return Some(376);
        }
        376 => {
            l.v662 = (9223372036854775807_i64 as u64);
            l.v677 = (l.v18 as i64);
            return Some(if ((0_i64 & 9223372036854775807_i64) == 0_i64) { 377 } else { 397 });
        }
        377 => {
            return Some(if (0_i64 != 0_i64) { 378 } else { 380 });
        }
        378 => {
            return Some(405);
        }
        379 => {
            return Some(380);
        }
        380 => {
            l.v40 = (0_i64 as i8);
            l.v41 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 381 } else { 394 });
        }
        381 => {
            return Some(382);
        }
        382 => {
            l.v3 = 0_i64;
            l.v42 = malloc(&[17_i64]);
            return Some(if (l.v42 != 0_i64) { 383 } else { 390 });
        }
        383 => {
            let _ = (l.v42, _mm_load_si128(&[0_i64]));
            let _ = (((l.v42.wrapping_add(1_i64)).wrapping_add(0_i64)), 109_i64);
            l.v44 = (3_i64.wrapping_mul(l.v41));
            let _ = ((l.v3.wrapping_add((8_i64.wrapping_mul(l.v44)))), 17_i64);
            let _ = ((l.v3.wrapping_add(((8_i64.wrapping_mul(l.v44)).wrapping_add(8_i64)))), l.v42);
            let _ = ((l.v3.wrapping_add(((8_i64.wrapping_mul(l.v44)).wrapping_add(16_i64)))), 17_i64);
            let _ = (0_i64, (l.v41.wrapping_add(1_i64)));
            return Some(if (((l.v40 as i64) == 0_i64) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[l.v43]) == 0_i64))) { 384 } else { 385 });
        }
        384 => {
            let _ = (0_i64, 1_i64);
            return Some(385);
        }
        385 => {
            l.v3 = l.v664;
            return Some(if ((_InterlockedExchangeAdd(&[0_i64, 3221225473_i64]).wrapping_sub(1073741823_i64)) >= 1073741824_i64) { 386 } else { 388 });
        }
        386 => {
            return Some(410);
        }
        387 => {
            return Some(388);
        }
        388 => {
            return Some(412);
        }
        389 => {
            return Some(390);
        }
        390 => {
            return Some(391);
        }
        391 => {
            let _ = sub_16c973(&[1_i64, 17_i64]);
            return Some(392);
        }
        392 => {
            let _ = sub_16c973(&[4_i64, 16_i64]);
            return Some(1366);
        }
        393 => {
            return Some(394);
        }
        394 => {
            return Some(395);
        }
        395 => {
            let _ = ({ let _ = 0_i64; ({ let _ = l.v41; ({ let _ = 1_i64; ({ let _ = 8_i64; 24_i64 }) }) }) });
            l.v41 = 0_i64;
            return Some(382);
        }
        396 => {
            return Some(397);
        }
        397 => {
            l.v114 = (sub_220540(&[(l.a1 as i64)]) as i8);
            return Some(if (0_i64 == 0_i64) { 398 } else { 403 });
        }
        398 => {
            l.v40 = (((l.v114 as i64) ^ 1_i64) as i8);
            l.v41 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 399 } else { 401 });
        }
        399 => {
            return Some(382);
        }
        _ => None,
    }
}

// split-helper 11/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part10(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchangeAdd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224bc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            return Some(401);
        }
        401 => {
            return Some(395);
        }
        402 => {
            return Some(403);
        }
        403 => {
            return Some(if ((l.v114 as i64) != 0_i64) { 404 } else { 408 });
        }
        404 => {
            return Some(405);
        }
        405 => {
            return Some(if (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[(l.a1 as i64)]) == 0_i64)) { 406 } else { 407 });
        }
        406 => {
            let _ = (0_i64, 1_i64);
            return Some(407);
        }
        407 => {
            return Some(408);
        }
        408 => {
            return Some(if ((_InterlockedExchangeAdd(&[0_i64, 3221225473_i64]).wrapping_sub(1073741823_i64)) >= 1073741824_i64) { 409 } else { 411 });
        }
        409 => {
            return Some(410);
        }
        410 => {
            let _ = sub_224bc0(&[0_i64]);
            return Some(411);
        }
        411 => {
            return Some(412);
        }
        412 => {
            l.v666 = ((((((l.v666 as i64) >> 8) << 8) | (((l.v3.wrapping_add(353_i64)) as u8) as i64))) as i128);
            l.v20 = ({ let _ = (({ let _ = (void(&[0_i64]), [0_i64]); 0_i64 }), [(l.v3.wrapping_add(568_i64))]); 0_i64 });
            l.v667 = (0_i64.wrapping_add(1_i64));
            let _ = ((l.v671 as i64), 1_i64);
            return Some(if (l.v20 != 0_i64) { 413 } else { 417 });
        }
        413 => {
            l.v21 = ((l.v3.wrapping_add(560_i64)) as u64);
            l.v22 = malloc(&[l.v20]);
            return Some(if (l.v22 == 0_i64) { 414 } else { 416 });
        }
        414 => {
            return Some(1588);
        }
        415 => {
            return Some(416);
        }
        416 => {
            let _ = ((l.v671 as i64), l.v22);
            let _ = memcpy(&[l.v22, (l.v21 as i64), l.v20]);
            return Some(417);
        }
        417 => {
            let _ = (((l.v679 as i64).wrapping_add(0_i64)), l.v20);
            l.v20 = ({ let _ = (({ let _ = (void(&[0_i64]), [0_i64]); 0_i64 }), [(l.v3.wrapping_add(592_i64))]); 0_i64 });
            return Some(if (l.v20 != 0_i64) { 418 } else { 422 });
        }
        418 => {
            l.v21 = ((l.v3.wrapping_add(584_i64)) as u64);
            l.v23 = malloc(&[(l.v3.wrapping_add(592_i64))]);
            return Some(if (l.v23 == 0_i64) { 419 } else { 421 });
        }
        419 => {
            return Some(1588);
        }
        420 => {
            return Some(421);
        }
        421 => {
            l.v667 = l.v23;
            let _ = memcpy(&[l.v23, (l.v21 as i64), l.v20]);
            return Some(422);
        }
        422 => {
            l.v665 = (l.v3.wrapping_add(520_i64));
            l.v681 = l.v20;
            return Some(if (l.v665 == 0_i64) { 423 } else { 424 });
        }
        423 => {
            l.v24 = (bcmp(&[(l.v3.wrapping_add(512_i64)), 0_i64, 6_i64]) as i32);
            l.v24 = ((((((l.v24 as i64) >> 8) << 8) | (((if ((l.v24 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) as u8) as i64))) as i32);
            l.v669 = (((((l.v669 as i64) >> 32) << 32) | (((l.v24 as i64) as u32) as i64)));
            return Some(425);
        }
        424 => {
            l.v669 = (((((l.v669 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(425);
        }
        425 => {
            l.v25 = ((l.v3.wrapping_add(1288_i64)) as i8);
            let _ = (((((l.v670 as i64).wrapping_add(0_i64)) as u8) as i64), 1_i64);
            l.v673 = ((((((l.v673 as i64) >> 8) << 8) | (((l.v25 as i64) as u8) as i64))) as f64);
            return Some(if (((l.v25 as i64) == 0_i64) && (((l.v3.wrapping_add(72_i64)) != 7_i64) || (bcmp(&[(l.v3.wrapping_add(64_i64)), 0_i64, 7_i64]) != 0_i64))) { 426 } else { 427 });
        }
        426 => {
            let _ = (((((l.v670 as i64).wrapping_add(0_i64)) as u8) as i64), (l.v3.wrapping_add(344_i64)));
            return Some(427);
        }
        427 => {
            let _ = (((l.v703 as i64).wrapping_add(0_i64)), (l.v3.wrapping_add(470_i64)));
            l.v668 = (((((l.v668 as i64) >> 8) << 8) | (((l.v3.wrapping_add(471_i64)) as u8) as i64)));
            l.v680 = (((((l.v680 as i64) >> 8) << 8) | (((l.v3.wrapping_add(472_i64)) as u8) as i64)));
            l.v21 = ((l.v3.wrapping_add(376_i64)) as u64);
            return Some(if ((l.v21 as i64) != 0_i64) { 428 } else { 432 });
        }
        428 => {
            l.v20 = ({ let _ = (({ let _ = (void(&[0_i64]), [0_i64]); 0_i64 }), [(l.v3.wrapping_add(368_i64))]); 0_i64 });
            l.v26 = malloc(&[(l.v3.wrapping_add(376_i64))]);
            return Some(if (l.v26 == 0_i64) { 429 } else { 431 });
        }
        429 => {
            return Some(1587);
        }
        430 => {
            return Some(431);
        }
        431 => {
            l.v672 = (l.v26 as f64);
            let _ = memcpy(&[l.v26, l.v20, (l.v21 as i64)]);
            return Some(433);
        }
        432 => {
            let _ = ((l.v672 as i64), 1_i64);
            return Some(433);
        }
        433 => {
            l.v27 = (l.v3.wrapping_add(448_i64));
            l.v678 = (l.v19 as i64);
            let _ = (((l.v686 as i64).wrapping_add(0_i64)), (l.v21 as i64));
            l.v693 = l.v27;
            return Some(if (l.v27 == 0_i64) { 434 } else { 436 });
        }
        434 => {
            let _ = (((l.v663 as i64).wrapping_add(0_i64)), 8_i64);
            return Some(452);
        }
        435 => {
            return Some(436);
        }
        436 => {
            l.v28 = (l.v3.wrapping_add(440_i64));
            l.v661 = (24_i64.wrapping_mul(l.v27));
            let _ = (((l.v663 as i64).wrapping_add(0_i64)), malloc(&[(24_i64.wrapping_mul(l.v27))]));
            return Some(if (((l.v663 as i64).wrapping_add(0_i64)) == 0_i64) { 437 } else { 439 });
        }
        437 => {
            let _ = sub_16c973(&[8_i64, l.v661]);
            return Some(653);
        }
        438 => {
            return Some(439);
        }
        439 => {
            l.v29 = 0_i64;
            l.v30 = l.v27;
            return Some(440);
        }
        _ => None,
    }
}

// split-helper 12/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part11(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            return Some(if (l.v661 != l.v29) { 441 } else { 451 });
        }
        441 => {
            let _ = (0_i64, (l.v28.wrapping_add(16_i64)));
            return Some(if (0_i64 != 0_i64) { 442 } else { 446 });
        }
        442 => {
            l.v32 = (l.v28.wrapping_add(8_i64));
            l.v33 = malloc(&[(l.v28.wrapping_add(16_i64))]);
            return Some(if (l.v33 == 0_i64) { 443 } else { 445 });
        }
        443 => {
            return Some(175);
        }
        444 => {
            return Some(445);
        }
        445 => {
            l.v31 = l.v33;
            let _ = memcpy(&[l.v33, l.v32, 0_i64]);
            return Some(447);
        }
        446 => {
            l.v31 = 1_i64;
            return Some(447);
        }
        447 => {
            l.v30 = (l.v30 as i64).wrapping_sub(1_i64) as i64;
            l.v28 = (l.v28 as i64).wrapping_add(24_i64);
            let _ = ((l.v29.wrapping_add(((l.v663 as i64).wrapping_add(0_i64)))), 0_i64);
            let _ = ((l.v29.wrapping_add((((l.v663 as i64).wrapping_add(0_i64)).wrapping_add(8_i64)))), l.v31);
            let _ = ((l.v29.wrapping_add((((l.v663 as i64).wrapping_add(0_i64)).wrapping_add(16_i64)))), 0_i64);
            l.v29 = (l.v29 as i64).wrapping_add(24_i64);
            return Some(if (l.v30 == 0_i64) { 448 } else { 450 });
        }
        448 => {
            return Some(451);
        }
        449 => {
            return Some(450);
        }
        450 => {
            return Some(440);
        }
        451 => {
            return Some(452);
        }
        452 => {
            // ((void (__fastcall *)(__m256i *))sub_9DED30)(&v1106);
            l.v661 = (((((l.v661 as i64) >> 32) << 32) | ((l.v1133 as u32) as i64)));
            l.v34 = ((l.v1133.wrapping_add(5_i64)) as u32);
            l.v35 = ((l.v1135 as i64) as u32);
            let _ = qmemcpy(&[l.v977, l.v1108, 24_i64]);
            let _ = qmemcpy(&[l.v887, l.v1109, 24_i64]);
            l.v711 = ((l.v1133.wrapping_add(7_i64)) as i128);
            l.v1552 = ((l.v1122 as i64) as i128);
            l.v1553 = l.v1123;
            let _ = qmemcpy(&[l.v1097, l.v1110, 24_i64]);
            let _ = qmemcpy(&[l.v869, l.v1111, 24_i64]);
            let _ = qmemcpy(&[l.v727, l.v1124, 24_i64]);
            l.v844 = ((l.v1125 as i64) as i128);
            let _ = ((l.v845 as i64), l.v1126);
            let _ = (0_i64, (l.v1127 as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), l.v1128);
            let _ = ((l.v735 as i64), l.v1130);
            l.v734 = ((l.v1129 as i64) as i128);
            let _ = ((l.v746.wrapping_add(0_i64)), l.v1132);
            l.v745 = ((l.v1131 as i64) as i128);
            l.v685 = ((((((l.v685 as i64) >> 8) << 8) | (((l.v1134 as i64) as u8) as i64))) as u64);
            let _ = ((l.v1102.wrapping_add(2_i64)), l.v1116);
            let _ = (l.v1102, _mm_loadu_si128(&[(l.v1115 as i64)]));
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 453 } else { 454 });
        }
        453 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(454);
        }
        454 => {
            return Some(if ((0_i64.wrapping_add(3_i64)) != 0_i64) { 455 } else { 456 });
        }
        455 => {
            let _ = free(&[(l.v1107 as i64)]);
            return Some(456);
        }
        456 => {
            return Some(if (l.v1120 > 0_i64) { 457 } else { 458 });
        }
        457 => {
            let _ = free(&[l.v1121]);
            return Some(458);
        }
        458 => {
            return Some(if (l.v1112 != 0_i64) { 459 } else { 460 });
        }
        459 => {
            let _ = free(&[l.v1113]);
            return Some(460);
        }
        460 => {
            l.v36 = l.v1118;
            l.v37 = l.v1119;
            return Some(if (l.v1119 != 0_i64) { 461 } else { 466 });
        }
        461 => {
            l.v38 = (l.v1118.wrapping_add(1_i64));
            return Some(462);
        }
        462 => {
            return Some(if ((l.v38.wrapping_sub(1_i64)) != 0_i64) { 463 } else { 464 });
        }
        463 => {
            return Some(464);
        }
        464 => {
            l.v38 = (l.v38 as i64).wrapping_add(3_i64);
            l.v37 = (l.v37 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v37 != 0_i64) { 462 } else { 465 });
        }
        465 => {
            return Some(466);
        }
        466 => {
            return Some(if (l.v1117 != 0_i64) { 467 } else { 468 });
        }
        467 => {
            let _ = free(&[l.v36]);
            return Some(468);
        }
        468 => {
            l.v39 = -1_i64;
            return Some(if ((l.v666 as i64) != 3_i64) { 469 } else { 471 });
        }
        469 => {
            return Some(489);
        }
        470 => {
            return Some(471);
        }
        471 => {
            return Some(if (((l.v679 as i64).wrapping_add(0_i64)) != 15_i64) { 472 } else { 485 });
        }
        472 => {
            return Some(if ((((l.v679 as i64).wrapping_add(0_i64)) <= 0_i64) || (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_loadu_si128(&[((l.v671 as i64).wrapping_add((((l.v679 as i64).wrapping_add(0_i64)).wrapping_sub(16_i64))))]), 0_i64])]) != 65535_i64)) { 473 } else { 475 });
        }
        473 => {
            return Some(489);
        }
        474 => {
            return Some(475);
        }
        475 => {
            return Some(476);
        }
        476 => {
            l.v39 = 36_i64;
            l.v59 = malloc(&[36_i64]);
            return Some(if (l.v59 == 0_i64) { 477 } else { 479 });
        }
        477 => {
            return Some(45);
        }
        478 => {
            return Some(479);
        }
        479 => {
            let _ = qmemcpy(&[(l.v59.wrapping_add(1_i64)), ("ets.beta.krunker.io/".as_ptr() as i64), 20_i64]);
            let _ = (l.v59, _mm_loadu_si128(&[0_i64]));
            l.v676 = l.v59;
            l.v45 = (1_i64 as u8);
            return Some(if (0_i64 == 2_i64) { 480 } else { 482 });
        }
        _ => None,
    }
}

// split-helper 13/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part12(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18baf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18bb40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a1930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            return Some(493);
        }
        481 => {
            return Some(482);
        }
        482 => {
            return Some(483);
        }
        483 => {
            let _ = sub_18baf0(&[]);
            return Some(493);
        }
        484 => {
            return Some(485);
        }
        485 => {
            return Some(if (bcmp(&[(l.v671 as i64), 0_i64, 15_i64]) == 0_i64) { 486 } else { 488 });
        }
        486 => {
            return Some(476);
        }
        487 => {
            return Some(488);
        }
        488 => {
            return Some(489);
        }
        489 => {
            l.v45 = (0_i64 as u8);
            return Some(if (0_i64 != 2_i64) { 490 } else { 492 });
        }
        490 => {
            return Some(483);
        }
        491 => {
            return Some(492);
        }
        492 => {
            return Some(493);
        }
        493 => {
            l.v46 = ((l.v34 as i64) as u32);
            l.v47 = ((l.v35 as i64) as u32);
            return Some(if (_InterlockedCompareExchange64(&[0_i64, 8_i64, 0_i64]) != 0_i64) { 494 } else { 495 });
        }
        494 => {
            let _ = sub_1a1930(&[0_i64]);
            return Some(495);
        }
        495 => {
            let _ = (0_i64, ((5_i64.wrapping_mul((l.v45 as i64))).wrapping_add(26_i64)));
            l.v48 = malloc(&[0_i64]);
            return Some(if (l.v48 == 0_i64) { 496 } else { 498 });
        }
        496 => {
            return Some(175);
        }
        497 => {
            return Some(498);
        }
        498 => {
            l.v49 = l.v48;
            l.v50 = 0_i64;
            return Some(if ((l.v45 as i64) != 0_i64) { 499 } else { 500 });
        }
        499 => {
            l.v50 = 0_i64;
            return Some(500);
        }
        500 => {
            let _ = memcpy(&[l.v48, l.v50, 0_i64]);
            return Some(if (0_i64 != 0_i64) { 501 } else { 502 });
        }
        501 => {
            let _ = free(&[0_i64]);
            return Some(502);
        }
        502 => {
            let _ = (0_i64, ((5_i64.wrapping_mul((l.v45 as i64))).wrapping_add(26_i64)));
            let _ = (0_i64, l.v49);
            let _ = (0_i64, ((5_i64.wrapping_mul((l.v45 as i64))).wrapping_add(26_i64)));
            l.v51 = malloc(&[0_i64]);
            return Some(if (l.v51 == 0_i64) { 503 } else { 505 });
        }
        503 => {
            return Some(175);
        }
        504 => {
            return Some(505);
        }
        505 => {
            l.v52 = l.v51;
            let _ = memcpy(&[l.v51, l.v49, 0_i64]);
            return Some(if (0_i64 != 0_i64) { 506 } else { 507 });
        }
        506 => {
            let _ = free(&[0_i64]);
            return Some(507);
        }
        507 => {
            let _ = (0_i64, 0_i64);
            let _ = (0_i64, l.v52);
            let _ = (0_i64, 0_i64);
            l.v53 = malloc(&[7_i64]);
            return Some(if (l.v53 == 0_i64) { 508 } else { 510 });
        }
        508 => {
            return Some(1066);
        }
        509 => {
            return Some(510);
        }
        510 => {
            l.v54 = l.v53;
            let _ = ((l.v53.wrapping_add(3_i64)), 825306672_i64);
            let _ = (l.v53, 808333361_i64);
            let _ = (0_i64, (l.v47 as i64));
            let _ = (0_i64, (l.v46 as i64));
            return Some(if (0_i64 != 0_i64) { 511 } else { 512 });
        }
        511 => {
            let _ = free(&[0_i64]);
            return Some(512);
        }
        512 => {
            let _ = (0_i64, 7_i64);
            let _ = (0_i64, l.v54);
            let _ = (0_i64, 7_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 > 0_i64) { 513 } else { 514 });
        }
        513 => {
            let _ = free(&[0_i64]);
            return Some(514);
        }
        514 => {
            let _ = (0_i64, l.v39);
            let _ = (0_i64, l.v676);
            let _ = (0_i64, 36_i64);
            return Some(if ((_InterlockedExchangeAdd64(&[0_i64, -8_i64]) & 1_i64) != 0_i64) { 515 } else { 527 });
        }
        515 => {
            let _ = sub_18bb40(&[0_i64]);
            return Some(if (0_i64 != 0_i64) { 516 } else { 518 });
        }
        516 => {
            return Some(531);
        }
        517 => {
            return Some(518);
        }
        518 => {
            return Some(519);
        }
        519 => {
            return Some(if (_InterlockedCompareExchange64(&[0_i64, 8_i64, 0_i64]) == 0_i64) { 520 } else { 522 });
        }
        _ => None,
    }
}

// split-helper 14/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part13(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a1930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            return Some(535);
        }
        521 => {
            return Some(522);
        }
        522 => {
            return Some(523);
        }
        523 => {
            let _ = sub_1a1930(&[0_i64]);
            return Some(if (0_i64 != 0_i64) { 524 } else { 526 });
        }
        524 => {
            return Some(525);
        }
        525 => {
            let _ = free(&[0_i64]);
            return Some(526);
        }
        526 => {
            return Some(539);
        }
        527 => {
            return Some(if (0_i64 == 0_i64) { 528 } else { 530 });
        }
        528 => {
            return Some(519);
        }
        529 => {
            return Some(530);
        }
        530 => {
            return Some(531);
        }
        531 => {
            let _ = (l.v1506, 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v1506);
            let _ = sub_225270(&[0_i64, 1_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if (_InterlockedCompareExchange64(&[0_i64, 8_i64, 0_i64]) != 0_i64) { 532 } else { 534 });
        }
        532 => {
            return Some(523);
        }
        533 => {
            return Some(534);
        }
        534 => {
            return Some(535);
        }
        535 => {
            return Some(if (0_i64 != 0_i64) { 536 } else { 538 });
        }
        536 => {
            return Some(525);
        }
        537 => {
            return Some(538);
        }
        538 => {
            return Some(539);
        }
        539 => {
            return Some(if (0_i64 != 0_i64) { 540 } else { 541 });
        }
        540 => {
            let _ = free(&[0_i64]);
            return Some(541);
        }
        541 => {
            return Some(if (0_i64 != 0_i64) { 542 } else { 543 });
        }
        542 => {
            let _ = free(&[(0_i64.wrapping_add(8_i64))]);
            return Some(543);
        }
        543 => {
            return Some(if (0_i64 != 0_i64) { 544 } else { 545 });
        }
        544 => {
            let _ = free(&[(0_i64.wrapping_add(8_i64))]);
            return Some(545);
        }
        545 => {
            return Some(if (0_i64 > 0_i64) { 546 } else { 547 });
        }
        546 => {
            let _ = free(&[0_i64]);
            return Some(547);
        }
        547 => {
            return Some(if (0_i64 > 0_i64) { 548 } else { 549 });
        }
        548 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(549);
        }
        549 => {
            return Some(if (0_i64 != 0_i64) { 550 } else { 551 });
        }
        550 => {
            let _ = free(&[(0_i64.wrapping_add(8_i64))]);
            return Some(551);
        }
        551 => {
            return Some(if (0_i64 != 0_i64) { 552 } else { 553 });
        }
        552 => {
            let _ = free(&[(0_i64.wrapping_add(8_i64))]);
            return Some(553);
        }
        553 => {
            return Some(if (0_i64 != 0_i64) { 554 } else { 555 });
        }
        554 => {
            let _ = free(&[0_i64]);
            return Some(555);
        }
        555 => {
            return Some(if (0_i64 > 0_i64) { 556 } else { 557 });
        }
        556 => {
            let _ = free(&[(0_i64.wrapping_add(8_i64))]);
            return Some(557);
        }
        557 => {
            return Some(if (0_i64 > 0_i64) { 558 } else { 559 });
        }
        558 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(559);
        }
        559 => {
            return Some(if (0_i64 > 0_i64) { 560 } else { 561 });
        }
        _ => None,
    }
}

// split-helper 15/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part14(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BYTE10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let BYTE8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(561);
        }
        561 => {
            return Some(if (0_i64 > 0_i64) { 562 } else { 563 });
        }
        562 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(563);
        }
        563 => {
            return Some(if (0_i64 > 0_i64) { 564 } else { 565 });
        }
        564 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(565);
        }
        565 => {
            return Some(if (0_i64 != 0_i64) { 566 } else { 567 });
        }
        566 => {
            let _ = free(&[(0_i64.wrapping_add(8_i64))]);
            return Some(567);
        }
        567 => {
            l.v19 = (0_i64 as u64);
            l.v55 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 568 } else { 573 });
        }
        568 => {
            l.v56 = (0_i64.wrapping_add(8_i64));
            return Some(569);
        }
        569 => {
            return Some(if ((l.v56.wrapping_sub(1_i64)) != 0_i64) { 570 } else { 571 });
        }
        570 => {
            return Some(571);
        }
        571 => {
            l.v56 = (l.v56 as i64).wrapping_add(3_i64);
            l.v55 = (l.v55 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v55 != 0_i64) { 569 } else { 572 });
        }
        572 => {
            return Some(573);
        }
        573 => {
            return Some(if (0_i64 != 0_i64) { 574 } else { 575 });
        }
        574 => {
            let _ = free(&[(l.v19 as i64)]);
            return Some(575);
        }
        575 => {
            let _ = (0_i64, ((l.v679 as i64).wrapping_add(0_i64)));
            let _ = (0_i64, (l.v671 as i64));
            let _ = (0_i64, ((l.v679 as i64).wrapping_add(0_i64)));
            let _ = (0_i64, l.v681);
            let _ = (0_i64, l.v667);
            let _ = (0_i64, l.v681);
            let _ = qmemcpy(&[0_i64, l.v977, 0_i64]);
            let _ = qmemcpy(&[0_i64, l.v887, 0_i64]);
            let _ = qmemcpy(&[0_i64, l.v1097, 0_i64]);
            let _ = qmemcpy(&[0_i64, l.v869, 0_i64]);
            let _ = (0_i64, ((l.v686 as i64).wrapping_add(0_i64)));
            let _ = (0_i64, (l.v672 as i64));
            let _ = (0_i64, ((l.v686 as i64).wrapping_add(0_i64)));
            let _ = qmemcpy(&[0_i64, l.v1102, 0_i64]);
            let _ = (0_i64, l.v693);
            let _ = (0_i64, ((l.v663 as i64).wrapping_add(0_i64)));
            let _ = (0_i64, l.v693);
            let _ = (0_i64, -1_i64);
            l.v57 = (_mm_loadu_si128(&[(l.v1552 as i64)]) as i128);
            let _ = (0_i64, (l.v1551 as i64));
            let _ = (0_i64, (l.v57 as i64));
            let _ = (0_i64, l.v1553);
            let _ = qmemcpy(&[0_i64, l.v727, 0_i64]);
            let _ = (0_i64, (l.v845 as i64));
            let _ = (0_i64, (l.v844 as i64));
            let _ = (0_i64, (0_i64.wrapping_add(2_i64)));
            let _ = (0_i64, 0_i64);
            let _ = (0_i64, (l.v735 as i64));
            let _ = (0_i64, (l.v734 as i64));
            let _ = (0_i64, (l.v746.wrapping_add(0_i64)));
            let _ = (0_i64, (l.v745 as i64));
            let _ = (0_i64, l.v661);
            let _ = (0_i64, l.v669);
            let _ = (0_i64, 0_i64);
            let _ = (0_i64, ((((l.v670 as i64).wrapping_add(0_i64)) as u8) as i64));
            let _ = (0_i64, _mm_cvtsi128_si32(&[_mm_load_si128(&[(l.v711 as i64)])]));
            let _ = (0_i64, ((l.v703 as i64).wrapping_add(0_i64)));
            let _ = (0_i64, l.v668);
            let _ = (0_i64, l.v680);
            let _ = (0_i64, (l.v685 as i64));
            let _ = (0_i64, (l.v47 as i64));
            let _ = (0_i64, (l.v666 as i64));
            l.v20 = l.v664;
            return Some(if ((_InterlockedExchangeAdd64(&[0_i64, -8_i64]) & 1_i64) != 0_i64) { 576 } else { 581 });
        }
        576 => {
            // ((void (__fastcall *)(__int64 (__fastcall **)()))sub_1A2060)(&off_3281108);
            return Some(if (l.v665 != 0_i64) { 577 } else { 579 });
        }
        577 => {
            return Some(585);
        }
        578 => {
            return Some(579);
        }
        579 => {
            return Some(580);
        }
        580 => {
            l.v58 = ((if (bcmp(&[(l.v664.wrapping_add(512_i64)), 0_i64, 6_i64]) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(586);
        }
        581 => {
            return Some(if (l.v665 == 0_i64) { 582 } else { 584 });
        }
        582 => {
            return Some(580);
        }
        583 => {
            return Some(584);
        }
        584 => {
            return Some(585);
        }
        585 => {
            l.v58 = (0_i64 != 0_i64);
            return Some(586);
        }
        586 => {
            let _ = ({ let _ = l.v1506; ({ let _ = (l.v666 as i64); (l.v58 as i64) }) });
            l.v115 = (1_i64 as i8);
            return Some(if (((((l.v673 as i64) as u8) as i64) == 0_i64) && (((l.v664.wrapping_add(72_i64)) != 7_i64) || (bcmp(&[(l.v664.wrapping_add(64_i64)), 0_i64, 7_i64]) != 0_i64))) { 587 } else { 588 });
        }
        587 => {
            l.v115 = ((l.v664.wrapping_add(344_i64)) as i8);
            return Some(588);
        }
        588 => {
            let _ = (BYTE10(&[(l.v1530 as i64)]), (l.v115 as i64));
            return Some(if ((l.v664.wrapping_add(353_i64)) == 3_i64) { 589 } else { 591 });
        }
        589 => {
            return Some(624);
        }
        590 => {
            return Some(591);
        }
        591 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v116 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 592 } else { 603 });
        }
        592 => {
            l.v117 = ((0_i64.wrapping_add(1_i64)) as i128);
            return Some(if ((0_i64.wrapping_add(2_i64)) >= 0_i64) { 593 } else { 598 });
        }
        593 => {
            let _ = (BYTE8(&[(l.v1530 as i64)]), (if ((0_i64.wrapping_add(1_i64)) == 3400000511170344040_i64) { 1_i64 } else { 0_i64 }));
            return Some(if (l.v1506 == 0_i64) { 594 } else { 596 });
        }
        594 => {
            return Some(602);
        }
        595 => {
            return Some(596);
        }
        596 => {
            return Some(600);
        }
        597 => {
            return Some(598);
        }
        598 => {
            return Some(if (l.v1506 != 0_i64) { 599 } else { 601 });
        }
        599 => {
            return Some(600);
        }
        _ => None,
    }
}

// split-helper 16/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part15(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        600 => {
            let _ = free(&[(l.v1506.wrapping_add(8_i64))]);
            return Some(601);
        }
        601 => {
            return Some(602);
        }
        602 => {
            let _ = (l.v1506, l.v116);
            let _ = ((l.v1506.wrapping_add(8_i64)), (l.v117 as i64));
            l.v20 = l.v664;
            return Some(603);
        }
        603 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 604 } else { 607 });
        }
        604 => {
            return Some(if (((l.v1525 as i64).wrapping_add(0_i64)) > 0_i64) { 605 } else { 606 });
        }
        605 => {
            let _ = free(&[((l.v1525 as i64).wrapping_add(1_i64))]);
            return Some(606);
        }
        606 => {
            l.v1526 = (0_i64.wrapping_add(2_i64));
            l.v1525 = (_mm_loadu_si128(&[0_i64]) as i128);
            return Some(607);
        }
        607 => {
            let _ = ({ let _ = (l.v1104 as i64); 0_i64 });
            return Some(if (((l.v1104 as i64).wrapping_add(0_i64)) != -1_i64) { 608 } else { 611 });
        }
        608 => {
            return Some(if ((l.v1506.wrapping_add(24_i64)) != 0_i64) { 609 } else { 610 });
        }
        609 => {
            let _ = free(&[(l.v1506.wrapping_add(32_i64))]);
            return Some(610);
        }
        610 => {
            let _ = ((l.v1507 as i64), l.v1105);
            let _ = ((l.v1506.wrapping_add(24_i64)), _mm_loadu_si128(&[(l.v1104 as i64)]));
            return Some(611);
        }
        611 => {
            let _ = ({ let _ = (l.v978 as i64); 0_i64 });
            return Some(if (((l.v978 as i64).wrapping_add(0_i64)) != -1_i64) { 612 } else { 615 });
        }
        612 => {
            return Some(if ((l.v1508.wrapping_add(8_i64)) != 0_i64) { 613 } else { 614 });
        }
        613 => {
            let _ = free(&[(l.v1508.wrapping_add(9_i64))]);
            return Some(614);
        }
        614 => {
            let _ = ((l.v1508.wrapping_add(10_i64)), (l.v979.wrapping_add(0_i64)));
            let _ = ((l.v1508.wrapping_add(8_i64)), _mm_loadu_si128(&[(l.v978 as i64)]));
            return Some(615);
        }
        615 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 616 } else { 619 });
        }
        616 => {
            return Some(if ((l.v1508.wrapping_add(11_i64)) != 0_i64) { 617 } else { 618 });
        }
        617 => {
            let _ = free(&[(l.v1508.wrapping_add(12_i64))]);
            return Some(618);
        }
        618 => {
            let _ = (l.v1509, (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v1508.wrapping_add(11_i64)), _mm_loadu_si128(&[0_i64]));
            return Some(619);
        }
        619 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 620 } else { 623 });
        }
        620 => {
            return Some(if ((l.v1509.wrapping_add(8_i64)) != 0_i64) { 621 } else { 622 });
        }
        621 => {
            let _ = free(&[(l.v1509.wrapping_add(16_i64))]);
            return Some(622);
        }
        622 => {
            let _ = (l.v1510, (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v1509.wrapping_add(8_i64)), _mm_loadu_si128(&[0_i64]));
            return Some(623);
        }
        623 => {
            return Some(624);
        }
        624 => {
            l.v21 = ((l.v20.wrapping_add(71_i64)) as u64);
            return Some(if ((l.v21 as i64) != 0_i64) { 625 } else { 632 });
        }
        625 => {
            l.v3 = (l.v20.wrapping_add(70_i64));
            l.v118 = malloc(&[(l.v20.wrapping_add(71_i64))]);
            return Some(if (l.v118 == 0_i64) { 626 } else { 628 });
        }
        626 => {
            return Some(1587);
        }
        627 => {
            return Some(628);
        }
        628 => {
            l.v119 = l.v118;
            let _ = memcpy(&[l.v118, l.v3, (l.v21 as i64)]);
            l.v120 = (l.v21 as i64);
            return Some(if ((l.v1527 as i64) > 0_i64) { 629 } else { 631 });
        }
        629 => {
            return Some(630);
        }
        630 => {
            let _ = free(&[((l.v1527 as i64).wrapping_add(1_i64))]);
            return Some(631);
        }
        631 => {
            return Some(636);
        }
        632 => {
            l.v120 = -1_i64;
            l.v119 = 1_i64;
            return Some(if ((l.v1527 as i64) > 0_i64) { 633 } else { 635 });
        }
        633 => {
            return Some(630);
        }
        634 => {
            return Some(635);
        }
        635 => {
            return Some(636);
        }
        636 => {
            let _ = ((l.v1527 as i64), l.v120);
            let _ = (((l.v1527 as i64).wrapping_add(1_i64)), l.v119);
            l.v1528 = ((l.v21 as i64) as u64);
            l.v3 = l.v664;
            return Some(if (l.v1511 == 0_i64) { 637 } else { 648 });
        }
        637 => {
            let _ = ({ let _ = 0_i64; ({ let _ = (l.v664.wrapping_add(632_i64)); (l.v664.wrapping_add(640_i64)) }) });
            l.v121 = (l.v1510.wrapping_add(16_i64));
            l.v122 = l.v1511;
            return Some(if (l.v1511 != 0_i64) { 638 } else { 645 });
        }
        638 => {
            l.v123 = ((l.v1510.wrapping_add(16_i64)).wrapping_add(32_i64));
            return Some(639);
        }
        639 => {
            return Some(if ((l.v123.wrapping_sub(4_i64)) != 0_i64) { 640 } else { 641 });
        }
        _ => None,
    }
}

// split-helper 17/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part16(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a1930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a85a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        640 => {
            let _ = free(&[(l.v123.wrapping_sub(3_i64))]);
            return Some(641);
        }
        641 => {
            return Some(if ((l.v123.wrapping_sub(1_i64)) != 0_i64) { 642 } else { 643 });
        }
        642 => {
            return Some(643);
        }
        643 => {
            l.v123 = (l.v123 as i64).wrapping_add(6_i64);
            l.v122 = (l.v122 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v122 != 0_i64) { 639 } else { 644 });
        }
        644 => {
            return Some(645);
        }
        645 => {
            return Some(if ((l.v1510.wrapping_add(8_i64)) != 0_i64) { 646 } else { 647 });
        }
        646 => {
            let _ = free(&[l.v121]);
            return Some(647);
        }
        647 => {
            l.v1511 = (0_i64.wrapping_add(2_i64));
            let _ = ((l.v1510.wrapping_add(8_i64)), _mm_loadu_si128(&[0_i64]));
            l.v3 = l.v664;
            return Some(648);
        }
        648 => {
            let _ = (((l.v1098 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v1098 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.v1099.wrapping_add(0_i64)).wrapping_add(0_i64)), (l.v1508.wrapping_add(11_i64)));
            let _ = ({ let _ = (l.v1104 as i64); (l.v1098 as i64) });
            return Some(if (((l.v1104 as i64).wrapping_add(0_i64)) == -1_i64) { 649 } else { 651 });
        }
        649 => {
            let _ = (0_i64, 8_i64);
            l.v671 = ((((((l.v671 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as i128);
            l.v19 = (0_i64 as u64);
            return Some(664);
        }
        650 => {
            return Some(651);
        }
        651 => {
            l.v124 = malloc(&[96_i64]);
            return Some(if (l.v124 == 0_i64) { 652 } else { 655 });
        }
        652 => {
            return Some(653);
        }
        653 => {
            let _ = sub_16c973(&[8_i64, 96_i64]);
            return Some(391);
        }
        654 => {
            return Some(655);
        }
        655 => {
            l.v125 = l.v124;
            let _ = (((l.v124.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v1105);
            let _ = (l.v124, (l.v1104 as i64));
            let _ = ((l.v973 as i64), 4_i64);
            let _ = (((l.v973 as i64).wrapping_add(1_i64)), l.v124);
            let _ = ((0_i64.wrapping_add(0_i64)), 1_i64);
            let _ = ((l.v979.wrapping_add(0_i64)), ((l.v1099.wrapping_add(0_i64)).wrapping_add(0_i64)));
            l.v978 = (_mm_loadu_si128(&[(l.v1098 as i64)]) as i128);
            l.v19 = (1_i64 as u64);
            l.v126 = 0_i64;
            let _ = (0_i64, (l.v973 as i64));
            return Some(656);
        }
        656 => {
            return Some(if true { 657 } else { 663 });
        }
        657 => {
            let _ = ({ let _ = 0_i64; (l.v978 as i64) });
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 658 } else { 660 });
        }
        658 => {
            return Some(663);
        }
        659 => {
            return Some(660);
        }
        660 => {
            return Some(if ((l.v19 as i64) == (l.v973 as i64)) { 661 } else { 662 });
        }
        661 => {
            let _ = sub_18ae00(&[(l.v973 as i64), (l.v19 as i64), 1_i64, 8_i64, 24_i64]);
            l.v125 = ((l.v973 as i64).wrapping_add(1_i64));
            return Some(662);
        }
        662 => {
            let _ = (((l.v125.wrapping_add(2_i64)).wrapping_add((l.v126.wrapping_add(1_i64)))), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v125.wrapping_add(((l.v126.wrapping_mul(8_i64)).wrapping_add(24_i64)))), _mm_loadu_si128(&[0_i64]));
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            l.v126 = (l.v126 as i64).wrapping_add(3_i64);
            return Some(656);
        }
        663 => {
            let _ = (0_i64, ((l.v973 as i64).wrapping_add(1_i64)));
            l.v671 = ((((((l.v671 as i64) >> 8) << 8) | (((if ((l.v973 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) as u8) as i64))) as i128);
            l.v3 = l.v664;
            return Some(664);
        }
        664 => {
            let _ = memcpy(&[0_i64, l.v1506, 464_i64]);
            return Some(if (0_i64 == 2_i64) { 665 } else { 670 });
        }
        665 => {
            return Some(if (_InterlockedCompareExchange64(&[0_i64, 8_i64, 0_i64]) == 0_i64) { 666 } else { 668 });
        }
        666 => {
            return Some(675);
        }
        667 => {
            return Some(668);
        }
        668 => {
            return Some(669);
        }
        669 => {
            let _ = sub_1a1930(&[0_i64]);
            return Some(674);
        }
        670 => {
            let _ = sub_1a85a0(&[]);
            return Some(if (_InterlockedCompareExchange64(&[0_i64, 8_i64, 0_i64]) != 0_i64) { 671 } else { 673 });
        }
        671 => {
            return Some(669);
        }
        672 => {
            return Some(673);
        }
        673 => {
            return Some(674);
        }
        674 => {
            return Some(675);
        }
        675 => {
            // ((void (__fastcall *)(void *))sub_B3EF90)(&unk_3284100);
            let _ = memcpy(&[0_i64, 0_i64, 464_i64]);
            return Some(if ((_InterlockedExchangeAdd64(&[0_i64, -8_i64]) & 1_i64) != 0_i64) { 676 } else { 690 });
        }
        676 => {
            // ((void (__fastcall *)(__int64 *))sub_1A85F0)(&qword_32840F8);
            return Some(if (0_i64 != 2_i64) { 677 } else { 679 });
        }
        677 => {
            return Some(694);
        }
        678 => {
            return Some(679);
        }
        679 => {
            return Some(680);
        }
        _ => None,
    }
}

// split-helper 18/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part17(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a1930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b3f1a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        680 => {
            return Some(if (_InterlockedCompareExchange64(&[0_i64, 8_i64, 0_i64]) == 0_i64) { 681 } else { 683 });
        }
        681 => {
            return Some(698);
        }
        682 => {
            return Some(683);
        }
        683 => {
            return Some(684);
        }
        684 => {
            let _ = sub_1a1930(&[0_i64]);
            l.v127 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 685 } else { 689 });
        }
        685 => {
            return Some(686);
        }
        686 => {
            return Some(if (_InterlockedDecrement64(&[l.v127]) == 0_i64) { 687 } else { 688 });
        }
        687 => {
            let _ = sub_b3f1a0(&[0_i64]);
            return Some(688);
        }
        688 => {
            return Some(689);
        }
        689 => {
            return Some(702);
        }
        690 => {
            return Some(if (0_i64 == 2_i64) { 691 } else { 693 });
        }
        691 => {
            return Some(680);
        }
        692 => {
            return Some(693);
        }
        693 => {
            return Some(694);
        }
        694 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            return Some(if (_InterlockedCompareExchange64(&[0_i64, 8_i64, 0_i64]) != 0_i64) { 695 } else { 697 });
        }
        695 => {
            return Some(684);
        }
        696 => {
            return Some(697);
        }
        697 => {
            return Some(698);
        }
        698 => {
            l.v127 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 699 } else { 701 });
        }
        699 => {
            return Some(686);
        }
        700 => {
            return Some(701);
        }
        701 => {
            return Some(702);
        }
        702 => {
            let _ = (0_i64, 0_i64);
            return Some(if ((_InterlockedExchangeAdd64(&[0_i64, -8_i64]) & 1_i64) != 0_i64) { 703 } else { 717 });
        }
        703 => {
            // ((void (__fastcall *)(__int64 *))sub_1A85F0)(&qword_3283C50);
            return Some(if (0_i64 != 2_i64) { 704 } else { 706 });
        }
        704 => {
            return Some(721);
        }
        705 => {
            return Some(706);
        }
        706 => {
            return Some(707);
        }
        707 => {
            return Some(if (_InterlockedCompareExchange64(&[0_i64, 8_i64, 0_i64]) == 0_i64) { 708 } else { 710 });
        }
        708 => {
            return Some(725);
        }
        709 => {
            return Some(710);
        }
        710 => {
            return Some(711);
        }
        711 => {
            let _ = sub_1a1930(&[0_i64]);
            l.v128 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 712 } else { 716 });
        }
        712 => {
            return Some(713);
        }
        713 => {
            return Some(if (_InterlockedDecrement64(&[l.v128]) == 0_i64) { 714 } else { 715 });
        }
        714 => {
            let _ = sub_b3f1a0(&[0_i64]);
            return Some(715);
        }
        715 => {
            return Some(716);
        }
        716 => {
            return Some(729);
        }
        717 => {
            return Some(if (0_i64 == 2_i64) { 718 } else { 720 });
        }
        718 => {
            return Some(707);
        }
        719 => {
            return Some(720);
        }
        _ => None,
    }
}

// split-helper 19/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part18(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aa8c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        720 => {
            return Some(721);
        }
        721 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            return Some(if (_InterlockedCompareExchange64(&[0_i64, 8_i64, 0_i64]) != 0_i64) { 722 } else { 724 });
        }
        722 => {
            return Some(711);
        }
        723 => {
            return Some(724);
        }
        724 => {
            return Some(725);
        }
        725 => {
            l.v128 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 726 } else { 728 });
        }
        726 => {
            return Some(713);
        }
        727 => {
            return Some(728);
        }
        728 => {
            return Some(729);
        }
        729 => {
            let _ = (0_i64, 0_i64);
            return Some(if ((_InterlockedExchangeAdd64(&[0_i64, -8_i64]) & 1_i64) != 0_i64) { 730 } else { 734 });
        }
        730 => {
            // ((void (__fastcall *)(__int64 *))sub_1A85F0)(&qword_3283C78);
            return Some(if ((l.v19 as i64) == 0_i64) { 731 } else { 733 });
        }
        731 => {
            return Some(975);
        }
        732 => {
            return Some(733);
        }
        733 => {
            return Some(738);
        }
        734 => {
            return Some(if ((l.v19 as i64) == 0_i64) { 735 } else { 737 });
        }
        735 => {
            return Some(975);
        }
        736 => {
            return Some(737);
        }
        737 => {
            return Some(738);
        }
        738 => {
            l.v129 = (0_i64.wrapping_add((24_i64.wrapping_mul((l.v19 as i64)))));
            l.v130 = 0_i64;
            return Some(739);
        }
        739 => {
            return Some(if (2_i64 != 0_i64) { 740 } else { 974 });
        }
        740 => {
            return Some(741);
        }
        741 => {
            return Some(if (2_i64 != 0_i64) { 742 } else { 910 });
        }
        742 => {
            l.v131 = l.v130;
            l.v132 = (l.v130.wrapping_add(24_i64));
            let _ = (0_i64, (l.v131.wrapping_add(16_i64)));
            return Some(if (0_i64 < 0_i64) { 743 } else { 745 });
        }
        743 => {
            return Some(999);
        }
        744 => {
            return Some(745);
        }
        745 => {
            let _ = (((l.v679 as i64).wrapping_add(0_i64)), (l.v131.wrapping_add(8_i64)));
            return Some(if (0_i64 != 0_i64) { 746 } else { 753 });
        }
        746 => {
            l.v133 = malloc(&[0_i64]);
            return Some(if (l.v133 == 0_i64) { 747 } else { 749 });
        }
        747 => {
            return Some(175);
        }
        748 => {
            return Some(749);
        }
        749 => {
            l.v134 = l.v133;
            let _ = memcpy(&[l.v133, ((l.v679 as i64).wrapping_add(0_i64)), 0_i64]);
            let _ = (((l.v663 as i64).wrapping_add(0_i64)), 0_i64);
            return Some(if (0_i64 != 2_i64) { 750 } else { 752 });
        }
        750 => {
            return Some(751);
        }
        751 => {
            let _ = sub_1aa8c0(&[]);
            return Some(752);
        }
        752 => {
            return Some(757);
        }
        753 => {
            l.v134 = 1_i64;
            let _ = (((l.v663 as i64).wrapping_add(0_i64)), 0_i64);
            return Some(if (0_i64 != 2_i64) { 754 } else { 756 });
        }
        754 => {
            return Some(751);
        }
        755 => {
            return Some(756);
        }
        756 => {
            return Some(757);
        }
        757 => {
            return Some(758);
        }
        758 => {
            l.v135 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
            return Some(if (l.v135 == 0_i64) { 758 } else { 759 });
        }
        759 => {
            l.v136 = (__OFSUB__(&[0_i64, 1_i64]) != 0_i64);
            let _ = ((l.v666 as i64), 0_i64);
            l.v667 = l.v129;
            l.v661 = l.v132;
            return Some(if (0_i64 != 1_i64) { 760 } else { 825 });
        }
        _ => None,
    }
}

// split-helper 20/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=760..800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part19(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let posix_memalign = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        760 => {
            l.v141 = 0_i64;
            l.v142 = _InterlockedIncrement64(&[0_i64]);
            return Some(if ((((if (l.v142 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v136 as i64)) | (if (l.v142 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 761 } else { 763 });
        }
        761 => {
            return Some(1959);
        }
        762 => {
            return Some(763);
        }
        763 => {
            l.v143 = ((l.v141.wrapping_add(33_i64)).wrapping_add(0_i64));
            return Some(if (l.v143 != 0_i64) { 764 } else { 768 });
        }
        764 => {
            return Some(if (_InterlockedIncrement64(&[l.v143]) <= 0_i64) { 765 } else { 767 });
        }
        765 => {
            return Some(1959);
        }
        766 => {
            return Some(767);
        }
        767 => {
            l.si128 = (_mm_load_si128(&[(l.v141.wrapping_add(33_i64))]) as i128);
            return Some(769);
        }
        768 => {
            l.si128 = (0_i64 as i128);
            return Some(769);
        }
        769 => {
            l.v670 = ((l.si128 as i64) as i128);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            l.v153 = (posix_memalign(&[0_i64, 128_i64, 1408_i64]) as i32);
            l.v155 = (0_i64.wrapping_add(0_i64));
            l.v149 = 0_i64;
            return Some(if ((l.v153 as i64) == 0_i64) { 770 } else { 771 });
        }
        770 => {
            l.v149 = (0_i64.wrapping_add(0_i64));
            return Some(771);
        }
        771 => {
            return Some(if (l.v149 == 0_i64) { 772 } else { 774 });
        }
        772 => {
            return Some(773);
        }
        773 => {
            let _ = sub_16c986(&[128_i64, 1408_i64]);
            return Some(774);
        }
        774 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 204_i64);
            let _ = ((l.v155.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v149.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v155.wrapping_add(32_i64)), l.v141);
            let _ = ((l.v155.wrapping_add(40_i64)), l.v135);
            let _ = ((l.v155.wrapping_add(48_i64)), 0_i64);
            let _ = ((l.v155.wrapping_add(56_i64)), ((l.v663 as i64).wrapping_add(0_i64)));
            let _ = ((l.v155.wrapping_add(64_i64)), l.v134);
            let _ = ((l.v155.wrapping_add(72_i64)), ((l.v663 as i64).wrapping_add(0_i64)));
            let _ = ((l.v155.wrapping_add(1296_i64)), 0_i64);
            let _ = ((l.v155.wrapping_add(1304_i64)), 0_i64);
            let _ = ((l.v155.wrapping_add(1320_i64)), 0_i64);
            let _ = ((l.v155.wrapping_add(1336_i64)), _mm_load_si128(&[(l.v670 as i64)]));
            let _ = ((l.v155.wrapping_add(24_i64)), ((l.v141.wrapping_add(22_i64)).wrapping_add(0_i64)));
            l.v150 = (((l.v141.wrapping_add(19_i64)).wrapping_add(1_i64)).wrapping_add((24_i64.wrapping_mul((l.v135 & ((l.v141.wrapping_add(21_i64)).wrapping_add(1_i64)))))));
            return Some(if (_InterlockedCompareExchange(&[l.v150, 1_i64, 0_i64]) != 0_i64) { 775 } else { 779 });
        }
        775 => {
            let _ = sub_220730(&[l.v150]);
            return Some(if ((0_i64 & 9223372036854775807_i64) == 0_i64) { 776 } else { 778 });
        }
        776 => {
            return Some(781);
        }
        777 => {
            return Some(778);
        }
        778 => {
            return Some(784);
        }
        779 => {
            return Some(if ((0_i64 & 9223372036854775807_i64) == 0_i64) { 780 } else { 783 });
        }
        780 => {
            return Some(781);
        }
        781 => {
            l.v156 = (0_i64 as i8);
            return Some(785);
        }
        782 => {
            return Some(783);
        }
        783 => {
            return Some(784);
        }
        784 => {
            l.v156 = ((sub_220540(&[l.v154]) ^ 1_i64) as i8);
            return Some(785);
        }
        785 => {
            let _ = ((0_i64.wrapping_add(3_i64)), l.v150);
            l.v1107 = ((((((l.v1107 as i64) >> 8) << 8) | (((l.v156 as i64) as u8) as i64))) as i128);
            let _ = ((0_i64.wrapping_add(1_i64)), ((l.v141.wrapping_add(20_i64)).wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v141.wrapping_add(21_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), l.v135);
            return Some(if (((l.v141.wrapping_add(22_i64)).wrapping_add(8_i64)) != 0_i64) { 786 } else { 800 });
        }
        786 => {
            return Some(if (((l.v156 as i64) == 0_i64) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[l.v154]) == 0_i64))) { 787 } else { 788 });
        }
        787 => {
            let _ = ((l.v150.wrapping_add(4_i64)), 1_i64);
            return Some(788);
        }
        788 => {
            return Some(if (_InterlockedExchange(&[l.v150, 0_i64]) == 2_i64) { 789 } else { 790 });
        }
        789 => {
            let _ = syscall(&[202_i64, l.v150, 129_i64, 1_i64]);
            return Some(790);
        }
        790 => {
            let _ = l.v155;
            l.v157 = ((_InterlockedExchangeAdd64(&[l.v149, -64_i64]).wrapping_shr((6_i64 as u32))) as u64);
            return Some(if ((l.v157 as i64) == 1_i64) { 791 } else { 792 });
        }
        791 => {
            let _ = l.v155;
            l.v3 = l.v664;
            l.v130 = l.v661;
            return Some(796);
        }
        792 => {
            l.v3 = l.v664;
            l.v130 = l.v661;
            return Some(if ((l.v157 as i64) == 0_i64) { 793 } else { 795 });
        }
        793 => {
            return Some(794);
        }
        794 => {
            let _ = sub_172620(&[0_i64, 39_i64, 0_i64]);
            return Some(795);
        }
        795 => {
            return Some(796);
        }
        796 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v135);
            l.v164 = ((l.v141.wrapping_add(32_i64)).wrapping_add(0_i64));
            return Some(if (l.v164 != 0_i64) { 797 } else { 798 });
        }
        797 => {
            let _ = ({ let _ = (l.v164.wrapping_add(((((((l.v141.wrapping_add(32_i64)).wrapping_add(1_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
            return Some(798);
        }
        798 => {
            let _ = (0_i64, (l.v666 as i64));
            return Some(820);
        }
        799 => {
            return Some(800);
        }
        _ => None,
    }
}

// split-helper 21/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=800..840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part20(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let posix_memalign = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d4920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        800 => {
            l.v159 = (l.v149.wrapping_add(16_i64));
            let _ = (((l.v1104 as i64).wrapping_add(0_i64)), (l.v155.wrapping_add((l.v159.wrapping_add(72_i64)))));
            return Some(if (((l.v1104 as i64).wrapping_add(0_i64)) != l.v135) { 801 } else { 803 });
        }
        801 => {
            return Some(802);
        }
        802 => {
            let _ = ({ let _ = 0_i64; ({ let _ = (l.v1104 as i64); ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = l.v147; 0_i64 }) }) }) }) });
            return Some(803);
        }
        803 => {
            let _ = (((l.v978 as i64).wrapping_add(0_i64)), l.v149);
            l.v160 = (l.v150.wrapping_add(8_i64));
            return Some(if (l.v160 == l.v149) { 804 } else { 806 });
        }
        804 => {
            return Some(805);
        }
        805 => {
            let _ = ({ let _ = (l.v150.wrapping_add(8_i64)); ({ let _ = (l.v978 as i64); 0_i64 }) });
            return Some(806);
        }
        806 => {
            let _ = ((l.v155.wrapping_add(((l.v159.wrapping_add(56_i64)).wrapping_add(8_i64)))), l.v160);
            l.v161 = ((l.v149.wrapping_add(16_i64)).wrapping_add(56_i64));
            let _ = ((l.v155.wrapping_add(l.v161)), 0_i64);
            return Some(if (l.v160 != 0_i64) { 807 } else { 808 });
        }
        807 => {
            l.v161 = ((l.v160.wrapping_add(16_i64)).wrapping_add(56_i64));
            let _ = ((l.v160.wrapping_add(l.v161)), l.v149);
            return Some(808);
        }
        808 => {
            let _ = ((l.v150.wrapping_add(8_i64)), l.v149);
            return Some(if ((l.v150.wrapping_add(16_i64)) == 0_i64) { 809 } else { 810 });
        }
        809 => {
            let _ = ((l.v150.wrapping_add(16_i64)), l.v149);
            return Some(810);
        }
        810 => {
            let _ = _InterlockedIncrement64(&[((l.v141.wrapping_add(20_i64)).wrapping_add(1_i64))]);
            let _ = _InterlockedIncrement64(&[(l.v141.wrapping_add(21_i64))]);
            return Some(if (((l.v156 as i64) == 0_i64) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[l.v161]) == 0_i64))) { 811 } else { 812 });
        }
        811 => {
            let _ = ((l.v150.wrapping_add(4_i64)), 1_i64);
            return Some(812);
        }
        812 => {
            return Some(if (_InterlockedExchange(&[l.v150, 0_i64]) == 2_i64) { 813 } else { 817 });
        }
        813 => {
            let _ = syscall(&[202_i64, l.v150, 129_i64, 1_i64]);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v135);
            l.v162 = ((l.v141.wrapping_add(32_i64)).wrapping_add(0_i64));
            return Some(if (l.v162 == 0_i64) { 814 } else { 816 });
        }
        814 => {
            return Some(819);
        }
        815 => {
            return Some(816);
        }
        816 => {
            return Some(823);
        }
        817 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v135);
            l.v162 = ((l.v141.wrapping_add(32_i64)).wrapping_add(0_i64));
            return Some(if (l.v162 == 0_i64) { 818 } else { 822 });
        }
        818 => {
            return Some(819);
        }
        819 => {
            let _ = sub_19d4920(&[0_i64, l.v155]);
            l.v3 = l.v664;
            let _ = (0_i64, (l.v666 as i64));
            l.v130 = l.v661;
            return Some(820);
        }
        820 => {
            let _ = (0_i64, ((l.v663 as i64).wrapping_add(0_i64)));
            return Some(882);
        }
        821 => {
            return Some(822);
        }
        822 => {
            return Some(823);
        }
        823 => {
            let _ = ({ let _ = (l.v162.wrapping_add(((((((l.v141.wrapping_add(32_i64)).wrapping_add(1_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
            return Some(819);
        }
        824 => {
            return Some(825);
        }
        825 => {
            l.v137 = 0_i64;
            l.v138 = _InterlockedIncrement64(&[0_i64]);
            return Some(if ((((if (l.v138 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v136 as i64)) | (if (l.v138 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 826 } else { 828 });
        }
        826 => {
            return Some(1959);
        }
        827 => {
            return Some(828);
        }
        828 => {
            l.v139 = ((l.v137.wrapping_add(49_i64)).wrapping_add(0_i64));
            return Some(if (l.v139 != 0_i64) { 829 } else { 833 });
        }
        829 => {
            return Some(if (_InterlockedIncrement64(&[l.v139]) <= 0_i64) { 830 } else { 832 });
        }
        830 => {
            return Some(1959);
        }
        831 => {
            return Some(832);
        }
        832 => {
            l.v140 = (_mm_load_si128(&[(l.v137.wrapping_add(49_i64))]) as i128);
            return Some(834);
        }
        833 => {
            l.v140 = (0_i64 as i128);
            return Some(834);
        }
        834 => {
            l.v670 = ((l.v140 as i64) as i128);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            l.v145 = (posix_memalign(&[0_i64, 128_i64, 1408_i64]) as i32);
            l.v148 = (0_i64.wrapping_add(0_i64));
            l.v149 = 0_i64;
            return Some(if ((l.v145 as i64) == 0_i64) { 835 } else { 836 });
        }
        835 => {
            l.v149 = (0_i64.wrapping_add(0_i64));
            return Some(836);
        }
        836 => {
            return Some(if (l.v149 == 0_i64) { 837 } else { 839 });
        }
        837 => {
            return Some(773);
        }
        838 => {
            return Some(839);
        }
        839 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 204_i64);
            let _ = ((l.v148.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v149.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v148.wrapping_add(32_i64)), l.v137);
            let _ = ((l.v148.wrapping_add(40_i64)), l.v135);
            let _ = ((l.v148.wrapping_add(48_i64)), 0_i64);
            let _ = ((l.v148.wrapping_add(56_i64)), ((l.v663 as i64).wrapping_add(0_i64)));
            let _ = ((l.v148.wrapping_add(64_i64)), l.v134);
            let _ = ((l.v148.wrapping_add(72_i64)), ((l.v663 as i64).wrapping_add(0_i64)));
            let _ = ((l.v148.wrapping_add(1296_i64)), 0_i64);
            let _ = ((l.v148.wrapping_add(1304_i64)), 0_i64);
            let _ = ((l.v148.wrapping_add(1320_i64)), 0_i64);
            let _ = ((l.v148.wrapping_add(1336_i64)), _mm_load_si128(&[(l.v670 as i64)]));
            let _ = ((l.v148.wrapping_add(24_i64)), ((l.v137.wrapping_add(33_i64)).wrapping_add(1_i64)));
            l.v150 = (((l.v137.wrapping_add(31_i64)).wrapping_add(0_i64)).wrapping_add((24_i64.wrapping_mul((l.v135 & ((l.v137.wrapping_add(33_i64)).wrapping_add(0_i64)))))));
            return Some(if (_InterlockedCompareExchange(&[l.v150, 1_i64, 0_i64]) != 0_i64) { 840 } else { 845 });
        }
        _ => None,
    }
}

// split-helper 22/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=840..880
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part21(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        840 => {
            let _ = sub_220730(&[l.v150]);
            return Some(if ((0_i64 & 9223372036854775807_i64) != 0_i64) { 841 } else { 843 });
        }
        841 => {
            return Some(849);
        }
        842 => {
            return Some(843);
        }
        843 => {
            return Some(844);
        }
        844 => {
            l.v151 = (0_i64 as i8);
            return Some(850);
        }
        845 => {
            return Some(if ((0_i64 & 9223372036854775807_i64) == 0_i64) { 846 } else { 848 });
        }
        846 => {
            return Some(844);
        }
        847 => {
            return Some(848);
        }
        848 => {
            return Some(849);
        }
        849 => {
            l.v151 = ((sub_220540(&[l.v146]) ^ 1_i64) as i8);
            return Some(850);
        }
        850 => {
            let _ = ((0_i64.wrapping_add(3_i64)), l.v150);
            l.v1107 = ((((((l.v1107 as i64) >> 8) << 8) | (((l.v151 as i64) as u8) as i64))) as i128);
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v137.wrapping_add(32_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), ((l.v137.wrapping_add(32_i64)).wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), l.v135);
            return Some(if (((l.v137.wrapping_add(34_i64)).wrapping_add(0_i64)) != 0_i64) { 851 } else { 862 });
        }
        851 => {
            return Some(if (((l.v151 as i64) == 0_i64) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[l.v146]) == 0_i64))) { 852 } else { 853 });
        }
        852 => {
            let _ = ((l.v150.wrapping_add(4_i64)), 1_i64);
            return Some(853);
        }
        853 => {
            return Some(if (_InterlockedExchange(&[l.v150, 0_i64]) == 2_i64) { 854 } else { 855 });
        }
        854 => {
            let _ = syscall(&[202_i64, l.v150, 129_i64, 1_i64]);
            return Some(855);
        }
        855 => {
            let _ = l.v148;
            l.v152 = ((_InterlockedExchangeAdd64(&[l.v149, -64_i64]).wrapping_shr((6_i64 as u32))) as u64);
            return Some(if ((l.v152 as i64) == 1_i64) { 856 } else { 857 });
        }
        856 => {
            let _ = l.v148;
            return Some(861);
        }
        857 => {
            return Some(if ((l.v152 as i64) == 0_i64) { 858 } else { 860 });
        }
        858 => {
            return Some(794);
        }
        859 => {
            return Some(860);
        }
        860 => {
            return Some(861);
        }
        861 => {
            l.v158 = 0_i64;
            let _ = (0_i64, (l.v666 as i64));
            return Some(877);
        }
        862 => {
            let _ = ((l.a1 as i64), (l.v149.wrapping_add(16_i64)));
            let _ = (((l.v1104 as i64).wrapping_add(0_i64)), (l.v148.wrapping_add(((l.a1 as i64).wrapping_add(72_i64)))));
            return Some(if (((l.v1104 as i64).wrapping_add(0_i64)) != l.v135) { 863 } else { 865 });
        }
        863 => {
            return Some(802);
        }
        864 => {
            return Some(865);
        }
        865 => {
            let _ = (((l.v978 as i64).wrapping_add(0_i64)), l.v149);
            let _ = (((l.a1 as i64).wrapping_add(1_i64)), (l.v150.wrapping_add(8_i64)));
            return Some(if (((l.a1 as i64).wrapping_add(1_i64)) == l.v149) { 866 } else { 868 });
        }
        866 => {
            return Some(805);
        }
        867 => {
            return Some(868);
        }
        868 => {
            let _ = ((l.v148.wrapping_add((((l.a1 as i64).wrapping_add(56_i64)).wrapping_add(8_i64)))), ((l.a1 as i64).wrapping_add(1_i64)));
            let _ = ((l.a1 as i64), ((l.v149.wrapping_add(16_i64)).wrapping_add(56_i64)));
            let _ = ((l.v148.wrapping_add((l.a1 as i64))), 0_i64);
            return Some(if (((l.a1 as i64).wrapping_add(1_i64)) != 0_i64) { 869 } else { 870 });
        }
        869 => {
            let _ = ((l.a1 as i64), ((((l.a1 as i64).wrapping_add(1_i64)).wrapping_add(16_i64)).wrapping_add(56_i64)));
            let _ = ((((l.a1 as i64).wrapping_add(1_i64)).wrapping_add((l.a1 as i64))), l.v149);
            return Some(870);
        }
        870 => {
            let _ = ((l.v150.wrapping_add(8_i64)), l.v149);
            let _ = (0_i64, (l.v666 as i64));
            return Some(if ((l.v150.wrapping_add(16_i64)) == 0_i64) { 871 } else { 872 });
        }
        871 => {
            let _ = ((l.v150.wrapping_add(16_i64)), l.v149);
            return Some(872);
        }
        872 => {
            let _ = _InterlockedIncrement64(&[(l.v137.wrapping_add(32_i64))]);
            let _ = _InterlockedIncrement64(&[((l.v137.wrapping_add(32_i64)).wrapping_add(1_i64))]);
            return Some(if (((l.v151 as i64) == 0_i64) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[(l.a1 as i64)]) == 0_i64))) { 873 } else { 874 });
        }
        873 => {
            let _ = ((l.v150.wrapping_add(4_i64)), 1_i64);
            return Some(874);
        }
        874 => {
            return Some(if (_InterlockedExchange(&[l.v150, 0_i64]) == 2_i64) { 875 } else { 876 });
        }
        875 => {
            let _ = syscall(&[202_i64, l.v150, 129_i64, 1_i64]);
            return Some(876);
        }
        876 => {
            l.v158 = l.v149;
            return Some(877);
        }
        877 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v135);
            l.v163 = ((l.v137.wrapping_add(48_i64)).wrapping_add(0_i64));
            return Some(if (l.v163 != 0_i64) { 878 } else { 879 });
        }
        878 => {
            let _ = ({ let _ = (l.v163.wrapping_add(((((((l.v137.wrapping_add(48_i64)).wrapping_add(1_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
            return Some(879);
        }
        879 => {
            let _ = (0_i64, ((l.v663 as i64).wrapping_add(0_i64)));
            return Some(if (l.v158 != 0_i64) { 880 } else { 881 });
        }
        _ => None,
    }
}

// split-helper 23/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=880..920
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part22(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d2530 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aae80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        880 => {
            let _ = sub_19d2530(&[(l.v137.wrapping_add(8_i64)), l.v158, 0_i64]);
            return Some(881);
        }
        881 => {
            l.v3 = l.v664;
            l.v130 = l.v661;
            return Some(882);
        }
        882 => {
            return Some(if (0_i64 != 2_i64) { 883 } else { 908 });
        }
        883 => {
            let _ = sub_1aae80(&[]);
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) != 0_i64) { 884 } else { 886 });
        }
        884 => {
            return Some(914);
        }
        885 => {
            return Some(886);
        }
        886 => {
            return Some(887);
        }
        887 => {
            return Some(if ((0_i64 & 9223372036854775807_i64) == 0_i64) { 888 } else { 890 });
        }
        888 => {
            return Some(918);
        }
        889 => {
            return Some(890);
        }
        890 => {
            return Some(891);
        }
        891 => {
            l.v168 = (sub_220540(&[(l.a1 as i64)]) as u32);
            l.v11 = (l.v168 as i64);
            l.v11 = (((((l.v11 as i64) >> 8) << 8) | ((((l.v168 as i64) ^ 1_i64) as u8) as i64)));
            return Some(if (0_i64 == 0_i64) { 892 } else { 894 });
        }
        892 => {
            return Some(922);
        }
        893 => {
            return Some(894);
        }
        894 => {
            return Some(895);
        }
        895 => {
            return Some(if (_InterlockedCompareExchange64(&[l.v149, 132_i64, 204_i64]) != 204_i64) { 896 } else { 897 });
        }
        896 => {
            l.v165 = (l.v149.wrapping_add(16_i64));
            l.v166 = l.v149;
            l.v167 = (l.v11 as u32);
            let _ = l.v166;
            l.v11 = (l.v167 as i64);
            return Some(897);
        }
        897 => {
            return Some(if ((l.v11 == 0_i64) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[(l.a1 as i64)]) == 0_i64))) { 898 } else { 899 });
        }
        898 => {
            let _ = (0_i64, 1_i64);
            return Some(899);
        }
        899 => {
            l.v129 = l.v667;
            return Some(if (_InterlockedExchange(&[0_i64, 0_i64]) == 2_i64) { 900 } else { 902 });
        }
        900 => {
            return Some(969);
        }
        901 => {
            return Some(902);
        }
        902 => {
            return Some(903);
        }
        903 => {
            return Some(if (l.v130 == l.v129) { 904 } else { 906 });
        }
        904 => {
            return Some(975);
        }
        905 => {
            return Some(906);
        }
        906 => {
            return Some(741);
        }
        907 => {
            return Some(908);
        }
        908 => {
            return Some(910);
        }
        909 => {
            return Some(741);
        }
        910 => {
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 911 } else { 913 });
        }
        911 => {
            return Some(887);
        }
        912 => {
            return Some(913);
        }
        913 => {
            return Some(914);
        }
        914 => {
            let _ = sub_220730(&[0_i64]);
            return Some(if ((0_i64 & 9223372036854775807_i64) != 0_i64) { 915 } else { 917 });
        }
        915 => {
            return Some(891);
        }
        916 => {
            return Some(917);
        }
        917 => {
            return Some(918);
        }
        918 => {
            l.v11 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 919 } else { 921 });
        }
        919 => {
            return Some(895);
        }
        _ => None,
    }
}

// split-helper 24/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=920..960
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part23(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a9c20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a15f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        920 => {
            return Some(921);
        }
        921 => {
            return Some(922);
        }
        922 => {
            let _ = (((((l.v670 as i64).wrapping_add(0_i64)) as u32) as i64), l.v11);
            return Some(if (0_i64 != 0_i64) { 923 } else { 927 });
        }
        923 => {
            l.v169 = malloc(&[0_i64]);
            return Some(if (l.v169 == 0_i64) { 924 } else { 926 });
        }
        924 => {
            return Some(175);
        }
        925 => {
            return Some(926);
        }
        926 => {
            l.v170 = l.v169;
            let _ = memcpy(&[l.v169, ((l.v679 as i64).wrapping_add(0_i64)), 0_i64]);
            return Some(928);
        }
        927 => {
            l.v170 = 1_i64;
            return Some(928);
        }
        928 => {
            l.v171 = (sub_a15f70(&[0_i64, 0_i64, l.v170, 0_i64]) as u64);
            return Some(if (0_i64 == 0_i64) { 929 } else { 930 });
        }
        929 => {
            l.v185 = ((l.v171 as i64) as u64);
            let _ = sub_1a9c20(&[]);
            l.v171 = ((l.v185 as i64) as u64);
            return Some(930);
        }
        930 => {
            let _ = (((l.a1 as i64).wrapping_add(1_i64)), 0_i64);
            l.v172 = 0_i64;
            let _ = ((l.a1 as i64), ((l.v171 as i64).wrapping_shr((57_i64 as u32))));
            l.v173 = (_mm_cvtsi32_si128(&[((l.v171 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v174 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v173 as i64), (l.v173 as i64)]), 0_i64]), 68_i64]) as i128);
            let _ = (0_i64, 0_i64);
            l.v176 = 0_i64;
            let _ = (((l.v679 as i64).wrapping_add(0_i64)), l.v170);
            return Some(931);
        }
        931 => {
            return Some(if (2_i64 != 0_i64) { 932 } else { 949 });
        }
        932 => {
            let _ = ((l.v177 as i64), (l.v172 & (l.v171 as i64)));
            l.v178 = (_mm_loadu_si128(&[(((l.a1 as i64).wrapping_add(1_i64)).wrapping_add((l.v177 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v178 as i64), (l.v174 as i64)])]));
            return Some(if (0_i64 == 0_i64) { 933 } else { 947 });
        }
        933 => {
            return Some(934);
        }
        934 => {
            l.v3 = l.v664;
            l.v11 = ((l.v663 as i64).wrapping_add(0_i64));
            return Some(if (0_i64 != 1_i64) { 935 } else { 940 });
        }
        935 => {
            let _ = (0_i64, _mm_movemask_epi8(&[(l.v178 as i64)]));
            return Some(if (0_i64 == 0_i64) { 936 } else { 939 });
        }
        936 => {
            let _ = (0_i64, 0_i64);
            return Some(937);
        }
        937 => {
            l.v171 = ((l.v176.wrapping_add(((l.v177 as i64).wrapping_add(16_i64)))) as u64);
            l.v176 = (l.v176 as i64).wrapping_add(16_i64);
            return Some(931);
        }
        938 => {
            return Some(939);
        }
        939 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (l.v172 & ((l.v177 as i64).wrapping_add(0_i64))));
            return Some(940);
        }
        940 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v178 as i64), -1_i64])]) != 0_i64) { 941 } else { 945 });
        }
        941 => {
            l.v183 = ((((l.a1 as i64).wrapping_add(1_i64)).wrapping_add(0_i64)) as i8);
            return Some(if ((l.v183 as i64) >= 0_i64) { 942 } else { 943 });
        }
        942 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_load_si128(&[((l.a1 as i64).wrapping_add(1_i64))])]));
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v183 = ((((l.a1 as i64).wrapping_add(1_i64)).wrapping_add(0_i64)) as i8);
            return Some(943);
        }
        943 => {
            let _ = ((((l.a1 as i64).wrapping_add(1_i64)).wrapping_add(0_i64)), (l.a1 as i64));
            let _ = ((((l.a1 as i64).wrapping_add(1_i64)).wrapping_add(((l.v172 & (0_i64.wrapping_sub(16_i64))).wrapping_add(16_i64)))), (l.a1 as i64));
            let _ = (0_i64, _mm_sub_epi64(&[_mm_loadu_si128(&[0_i64]), _mm_shuffle_pd(&[_mm_cvtsi32_si128(&[((l.v183 as i64) & 1_i64)]), 0_i64, 2_i64])]));
            l.v184 = (((l.a1 as i64).wrapping_add(1_i64)).wrapping_sub((32_i64.wrapping_mul(0_i64))));
            let _ = ((l.v184.wrapping_sub(32_i64)), ((l.v663 as i64).wrapping_add(0_i64)));
            let _ = ((l.v184.wrapping_sub(24_i64)), ((l.v679 as i64).wrapping_add(0_i64)));
            let _ = ((l.v184.wrapping_sub(16_i64)), ((l.v663 as i64).wrapping_add(0_i64)));
            let _ = ((l.v184.wrapping_sub(8_i64)), l.v149);
            l.v129 = l.v667;
            l.v130 = l.v661;
            return Some(963);
        }
        944 => {
            return Some(945);
        }
        945 => {
            let _ = (0_i64, 1_i64);
            return Some(937);
        }
        946 => {
            return Some(947);
        }
        947 => {
            return Some(949);
        }
        948 => {
            return Some(931);
        }
        949 => {
            l.v673 = ((l.v177 as i64) as f64);
            l.v665 = ((l.a1 as i64).wrapping_add(1_i64));
            l.v669 = (l.a1 as i64);
            l.v681 = l.v172;
            l.v703 = ((l.v174 as i64) as i128);
            l.v668 = l.v176;
            l.v680 = 0_i64;
            l.v686 = ((l.v178 as i64) as i128);
            return Some(950);
        }
        950 => {
            return Some(if true { 951 } else { 958 });
        }
        951 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v179 = (((l.a1 as i64).wrapping_add(1_i64)).wrapping_sub((32_i64.wrapping_mul((l.v172 & ((l.v177 as i64).wrapping_add(0_i64)))))));
            return Some(if ((((l.v663 as i64).wrapping_add(0_i64)) == (l.v179.wrapping_sub(16_i64))) && (bcmp(&[((l.v679 as i64).wrapping_add(0_i64)), (l.v179.wrapping_sub(24_i64)), ((l.v663 as i64).wrapping_add(0_i64))]) == 0_i64)) { 952 } else { 954 });
        }
        952 => {
            return Some(958);
        }
        953 => {
            return Some(954);
        }
        954 => {
            l.v180 = ((0_i64.wrapping_sub(1_i64)) as u32);
            l.v180 = ((((((l.v180 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as u32);
            l.v327 = ((if ((l.v180 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (0_i64, (l.v180 as i64));
            l.v177 = ((l.v673 as i64) as f64);
            let _ = (((l.a1 as i64).wrapping_add(1_i64)), l.v665);
            let _ = ((l.a1 as i64), l.v669);
            l.v172 = l.v681;
            l.v174 = (_mm_load_si128(&[(l.v703 as i64)]) as i128);
            l.v176 = l.v668;
            let _ = (0_i64, l.v680);
            l.v178 = (_mm_load_si128(&[(l.v686 as i64)]) as i128);
            return Some(if ((l.v327 as i64) != 0_i64) { 955 } else { 957 });
        }
        955 => {
            return Some(934);
        }
        956 => {
            return Some(957);
        }
        957 => {
            return Some(950);
        }
        958 => {
            l.v182 = (l.v179.wrapping_sub(8_i64));
            let _ = ((l.v179.wrapping_sub(8_i64)), l.v149);
            return Some(if (((l.v663 as i64).wrapping_add(0_i64)) != 0_i64) { 959 } else { 960 });
        }
        959 => {
            let _ = free(&[((l.v679 as i64).wrapping_add(0_i64))]);
            return Some(960);
        }
        _ => None,
    }
}

// split-helper 25/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=960..1000
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part24(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_1a1930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4fec0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a50030 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70a60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        960 => {
            l.v3 = l.v664;
            l.v129 = l.v667;
            l.v130 = l.v661;
            return Some(if (_InterlockedCompareExchange64(&[l.v182, 132_i64, 204_i64]) != 204_i64) { 961 } else { 962 });
        }
        961 => {
            let _ = l.v182;
            return Some(962);
        }
        962 => {
            return Some(963);
        }
        963 => {
            return Some(if ((((((l.v670 as i64).wrapping_add(0_i64)) as u8) as i64) == 0_i64) && (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[(l.a1 as i64)]) == 0_i64))) { 964 } else { 965 });
        }
        964 => {
            let _ = (0_i64, 1_i64);
            return Some(965);
        }
        965 => {
            let _ = (0_i64, (l.v666 as i64));
            return Some(if (_InterlockedExchange(&[0_i64, 0_i64]) != 2_i64) { 966 } else { 968 });
        }
        966 => {
            return Some(903);
        }
        967 => {
            return Some(968);
        }
        968 => {
            return Some(969);
        }
        969 => {
            let _ = syscall(&[202_i64, 0_i64, 129_i64, 1_i64]);
            return Some(if (l.v130 != l.v129) { 970 } else { 972 });
        }
        970 => {
            return Some(739);
        }
        971 => {
            return Some(972);
        }
        972 => {
            return Some(974);
        }
        973 => {
            return Some(739);
        }
        974 => {
            return Some(975);
        }
        975 => {
            return Some(if (0_i64 != 0_i64) { 976 } else { 980 });
        }
        976 => {
            let _ = (((l.v978 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v978 as i64));
            let _ = sub_225270(&[0_i64, 1_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if (_InterlockedCompareExchange64(&[0_i64, 8_i64, 0_i64]) != 0_i64) { 977 } else { 979 });
        }
        977 => {
            return Some(984);
        }
        978 => {
            return Some(979);
        }
        979 => {
            return Some(985);
        }
        980 => {
            return Some(if (_InterlockedCompareExchange64(&[0_i64, 8_i64, 0_i64]) == 0_i64) { 981 } else { 983 });
        }
        981 => {
            return Some(986);
        }
        982 => {
            return Some(983);
        }
        983 => {
            return Some(984);
        }
        984 => {
            let _ = sub_1a1930(&[0_i64]);
            return Some(985);
        }
        985 => {
            return Some(986);
        }
        986 => {
            let _ = sub_b70a60(&[0_i64, 0_i64, 8_i64]);
            l.v20 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 987 } else { 991 });
        }
        987 => {
            let _ = sub_a4fec0(&[(0_i64.wrapping_add(1_i64)), 0_i64]);
            l.v188 = sub_a50030(&[]);
            return Some(if (l.v188 == 0_i64) { 988 } else { 990 });
        }
        988 => {
            return Some(1013);
        }
        989 => {
            return Some(990);
        }
        990 => {
            return Some(997);
        }
        991 => {
            l.v187 = (0_i64.wrapping_add(1_i64));
            let _ = sub_a4fec0(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            return Some(if (l.v20 != 0_i64) { 992 } else { 993 });
        }
        992 => {
            let _ = free(&[l.v187]);
            return Some(993);
        }
        993 => {
            l.v188 = sub_a50030(&[]);
            return Some(if (l.v188 == 0_i64) { 994 } else { 996 });
        }
        994 => {
            return Some(1013);
        }
        995 => {
            return Some(996);
        }
        996 => {
            return Some(997);
        }
        997 => {
            l.v21 = (l.v11 as u64);
            return Some(if (l.v11 < 0_i64) { 998 } else { 1000 });
        }
        998 => {
            return Some(999);
        }
        999 => {
            let _ = sub_16c9a0(&[(l.a1 as i64), ((l.a1 as i64).wrapping_add(1_i64)), l.v11]);
            return Some(1000);
        }
        _ => None,
    }
}

// split-helper 26/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=1000..1040
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part25(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18bb40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a501d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a592c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70a60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1000 => {
            return Some(if (l.v11 != 0_i64) { 1001 } else { 1005 });
        }
        1001 => {
            l.v3 = l.v188;
            l.v189 = malloc(&[l.v11]);
            return Some(if (l.v189 == 0_i64) { 1002 } else { 1004 });
        }
        1002 => {
            return Some(1587);
        }
        1003 => {
            return Some(1004);
        }
        1004 => {
            l.v190 = l.v189;
            let _ = memcpy(&[l.v189, l.v3, (l.v21 as i64)]);
            let _ = sub_a592c0(&[0_i64]);
            l.v191 = (0_i64.wrapping_add(1_i64));
            l.v192 = ((0_i64.wrapping_add(1_i64)) as i128);
            l.v193 = l.v190;
            l.v194 = ((l.v21 as i64) as u64);
            return Some(1006);
        }
        1005 => {
            let _ = sub_a592c0(&[0_i64]);
            l.v191 = (0_i64.wrapping_add(1_i64));
            l.v190 = (0_i64.wrapping_add(1_i64));
            l.v193 = 1_i64;
            l.v192 = ((0_i64.wrapping_add(1_i64)) as i128);
            l.v194 = (0_i64 as u64);
            return Some(1006);
        }
        1006 => {
            l.v195 = sub_a501d0(&[(l.v192 as i64), ((l.v192 as i64).wrapping_add(1_i64)), l.v193, (l.v194 as i64)]);
            return Some(if ((l.v195 != 0_i64) && ((((l.v195 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((l.v195 & 3_i64) != 0_i64))) { 1007 } else { 1008 });
        }
        1007 => {
            let _ = (l.v195.wrapping_sub(1_i64));
            return Some(1008);
        }
        1008 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 1009 } else { 1010 });
        }
        1009 => {
            let _ = free(&[l.v191]);
            return Some(1010);
        }
        1010 => {
            l.v3 = l.v664;
            return Some(if ((l.v21 as i64) != 0_i64) { 1011 } else { 1012 });
        }
        1011 => {
            let _ = free(&[l.v190]);
            return Some(1012);
        }
        1012 => {
            return Some(1013);
        }
        1013 => {
            return Some(if ((_InterlockedExchangeAdd64(&[0_i64, -8_i64]) & 1_i64) != 0_i64) { 1014 } else { 1018 });
        }
        1014 => {
            let _ = sub_18bb40(&[0_i64]);
            return Some(if ((l.v19 as i64) != 0_i64) { 1015 } else { 1017 });
        }
        1015 => {
            return Some(1020);
        }
        1016 => {
            return Some(1017);
        }
        1017 => {
            return Some(1026);
        }
        1018 => {
            return Some(if ((l.v19 as i64) != 0_i64) { 1019 } else { 1025 });
        }
        1019 => {
            return Some(1020);
        }
        1020 => {
            l.v196 = (0_i64.wrapping_add(8_i64));
            return Some(1021);
        }
        1021 => {
            return Some(if ((l.v196.wrapping_sub(1_i64)) != 0_i64) { 1022 } else { 1023 });
        }
        1022 => {
            return Some(1023);
        }
        1023 => {
            l.v196 = (l.v196 as i64).wrapping_add(3_i64);
            l.v19 = (l.v19 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v19 as i64) != 0_i64) { 1021 } else { 1024 });
        }
        1024 => {
            return Some(1025);
        }
        1025 => {
            return Some(1026);
        }
        1026 => {
            return Some(if ((l.v671 as i64) == 0_i64) { 1027 } else { 1028 });
        }
        1027 => {
            let _ = free(&[0_i64]);
            return Some(1028);
        }
        1028 => {
            l.v3 = (l.v3.wrapping_add(469_i64));
            let _ = l.v1506;
            l.v197 = (memset(&[(l.v1551 as i64), 0_i64, 560_i64]) as u8);
            l.v198 = (0_i64 as i128);
            l.v975 = (0_i64 as i128);
            let _ = memset(&[0_i64, 0_i64, 0_i64]);
            l.v973 = (0_i64 as i128);
            l.v1098 = (_mm_load_si128(&[0_i64]) as i128);
            let _ = ((l.v1099.wrapping_add(0_i64)), (l.v1098 as i64));
            let _ = ((l.v1099.wrapping_add(1_i64)), (l.v1098 as i64));
            let _ = (((l.v1099.wrapping_add(1_i64)).wrapping_add(15_i64)), (l.v1098 as i64));
            let _ = ((l.v977.wrapping_add(0_i64)), (l.v1098 as i64));
            let _ = (((l.v977.wrapping_add(0_i64)).wrapping_add(2_i64)), (l.v1098 as i64));
            let _ = ((l.v977.wrapping_add(1_i64)), (l.v1098 as i64));
            let _ = ((((l.v977.wrapping_add(1_i64)).wrapping_add(1_i64)).wrapping_add(7_i64)), (l.v1098 as i64));
            return Some(if (l.v3 != 1_i64) { 1029 } else { 1031 });
        }
        1029 => {
            l.v199 = 2_i64;
            l.v662 = ((((((l.v662 as i64) >> 8) << 8) | (((l.v197 as i64) as u8) as i64))) as u64);
            return Some(1361);
        }
        1030 => {
            return Some(1031);
        }
        1031 => {
            let _ = sub_b70a60(&[0_i64, 0_i64, 25_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 1032 } else { 1033 });
        }
        1032 => {
            let _ = (0_i64, 0_i64);
            return Some(1039);
        }
        1033 => {
            return Some(if ((0_i64.wrapping_add(2_i64)) == 4_i64) { 1034 } else { 1035 });
        }
        1034 => {
            let _ = (((0_i64 as u8) as i64), (if ((0_i64.wrapping_add(1_i64)) == 1702195828_i64) { 1_i64 } else { 0_i64 }));
            return Some(1036);
        }
        1035 => {
            let _ = (0_i64, 0_i64);
            return Some(1036);
        }
        1036 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 1037 } else { 1038 });
        }
        1037 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(1038);
        }
        1038 => {
            return Some(1039);
        }
        1039 => {
            let _ = sub_b70a60(&[(l.v978 as i64), 0_i64, 13_i64]);
            return Some(if (((l.v978 as i64).wrapping_add(0_i64)) != -1_i64) { 1040 } else { 1046 });
        }
        _ => None,
    }
}

// split-helper 27/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=1040..1080
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part26(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_afad50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_afaf30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70a60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1040 => {
            l.v200 = ((l.v978 as i64).wrapping_add(1_i64));
            let _ = (((l.v663 as i64).wrapping_add(0_i64)), (l.v979.wrapping_add(0_i64)));
            return Some(if ((l.v979.wrapping_add(0_i64)) != 0_i64) { 1041 } else { 1043 });
        }
        1041 => {
            l.v673 = ((l.v978 as i64) as f64);
            return Some(1050);
        }
        1042 => {
            return Some(1043);
        }
        1043 => {
            return Some(if (((l.v978 as i64).wrapping_add(0_i64)) != 0_i64) { 1044 } else { 1045 });
        }
        1044 => {
            let _ = free(&[((l.v978 as i64).wrapping_add(1_i64))]);
            return Some(1045);
        }
        1045 => {
            return Some(1046);
        }
        1046 => {
            let _ = (((l.v663 as i64).wrapping_add(0_i64)), 7_i64);
            l.v201 = malloc(&[7_i64]);
            return Some(if (l.v201 == 0_i64) { 1047 } else { 1049 });
        }
        1047 => {
            return Some(1066);
        }
        1048 => {
            return Some(1049);
        }
        1049 => {
            l.v200 = l.v201;
            let _ = ((l.v201.wrapping_add(3_i64)), 1953264993_i64);
            let _ = (l.v201, 1634100580_i64);
            let _ = ((l.v673 as i64), 7_i64);
            return Some(1050);
        }
        1050 => {
            let _ = sub_b70a60(&[(l.v978 as i64), 0_i64, 14_i64]);
            l.v202 = (((l.v978 as i64).wrapping_add(0_i64)) as i32);
            return Some(if (((l.v978 as i64).wrapping_add(0_i64)) != -1_i64) { 1051 } else { 1057 });
        }
        1051 => {
            l.v203 = ((l.v978 as i64).wrapping_add(1_i64));
            l.v204 = (l.v979.wrapping_add(0_i64));
            return Some(if ((l.v979.wrapping_add(0_i64)) != 0_i64) { 1052 } else { 1054 });
        }
        1052 => {
            l.v202 = ((((((l.v202 as i64) >> 8) << 8) | (((if (((l.v978 as i64).wrapping_add(0_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) as u8) as i64))) as i32);
            let _ = (((l.v703 as i64).wrapping_add(0_i64)), (l.v202 as i64));
            return Some(1061);
        }
        1053 => {
            return Some(1054);
        }
        1054 => {
            return Some(if (((l.v978 as i64).wrapping_add(0_i64)) != 0_i64) { 1055 } else { 1056 });
        }
        1055 => {
            let _ = free(&[((l.v978 as i64).wrapping_add(1_i64))]);
            return Some(1056);
        }
        1056 => {
            return Some(1057);
        }
        1057 => {
            l.v204 = 15_i64;
            l.v205 = malloc(&[15_i64]);
            return Some(if (l.v205 == 0_i64) { 1058 } else { 1060 });
        }
        1058 => {
            return Some(46);
        }
        1059 => {
            return Some(1060);
        }
        1060 => {
            l.v203 = l.v205;
            let _ = qmemcpy(&[l.v205, ("{\"default\": {}}".as_ptr() as i64), 15_i64]);
            let _ = (((l.v703 as i64).wrapping_add(0_i64)), 0_i64);
            return Some(1061);
        }
        1061 => {
            let _ = (((l.v978 as i64).wrapping_add(0_i64)), l.v203);
            let _ = (((l.v978 as i64).wrapping_add(1_i64)), l.v204);
            let _ = (l.v979, 0_i64);
            l.v691 = l.v203;
            let _ = ((l.v979.wrapping_add(2_i64)), l.v203);
            let _ = ((l.v979.wrapping_add(3_i64)), l.v204);
            let _ = ({ let _ = l.v887; (l.v978 as i64) });
            l.v206 = ((l.v887.wrapping_add(0_i64)) as i8);
            l.v681 = (((((l.v681 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v662 = ((((((l.v662 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as u64);
            l.v661 = l.v200;
            return Some(if ((((l.v887.wrapping_add(0_i64)) as u8) as i64) == 5_i64) { 1062 } else { 1064 });
        }
        1062 => {
            l.v207 = (l.v887.wrapping_add(1_i64));
            l.v679 = (_mm_loadu_si128(&[(l.v887.wrapping_add(2_i64))]) as i128);
            return Some(1083);
        }
        1063 => {
            return Some(1064);
        }
        1064 => {
            let _ = ((l.v869.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v869.wrapping_add(2_i64)), 0_i64);
            l.v208 = malloc(&[7_i64]);
            return Some(if (l.v208 == 0_i64) { 1065 } else { 1068 });
        }
        1065 => {
            return Some(1066);
        }
        1066 => {
            let _ = sub_16c973(&[1_i64, 7_i64]);
            return Some(1959);
        }
        1067 => {
            return Some(1068);
        }
        1068 => {
            let _ = ((l.v208.wrapping_add(3_i64)), 1953264993_i64);
            let _ = (l.v208, 1634100580_i64);
            let _ = ((l.v1097.wrapping_add(0_i64)), 7_i64);
            let _ = ((l.v1097.wrapping_add(1_i64)), l.v208);
            let _ = ((l.v1097.wrapping_add(2_i64)), 7_i64);
            let _ = (((l.v978 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v979.wrapping_add(1_i64)), 0_i64);
            let _ = (((l.v978 as i64).wrapping_add(0_i64)), 5_i64);
            let _ = sub_afad50(&[(l.v1104 as i64), l.v869, l.v1097, (l.v978 as i64)]);
            return Some(if (((l.v1104 as i64).wrapping_add(0_i64)) != -1_i64) { 1069 } else { 1070 });
        }
        1069 => {
            let _ = sub_afaf30(&[(l.v1104 as i64), l.v211, l.v209, l.v210]);
            return Some(1070);
        }
        1070 => {
            l.v207 = (l.v869.wrapping_add(0_i64));
            l.v679 = (_mm_loadu_si128(&[(l.v869.wrapping_add(1_i64))]) as i128);
            return Some(if ((l.v206 as i64) != -1_i64) { 1071 } else { 1073 });
        }
        1071 => {
            let _ = sub_afaf30(&[l.v887, l.v211, l.v209, l.v210]);
            return Some(1083);
        }
        1072 => {
            return Some(1073);
        }
        1073 => {
            l.v212 = (l.v887.wrapping_add(1_i64));
            return Some(if ((l.v887.wrapping_add(1_i64)) == 1_i64) { 1074 } else { 1078 });
        }
        1074 => {
            l.v214 = (((l.v887.wrapping_add(1_i64)).wrapping_add(8_i64)) & 3_i64);
            return Some(if (((l.v214.wrapping_sub(2_i64)) >= 2_i64) && (l.v214 != 0_i64)) { 1075 } else { 1077 });
        }
        1075 => {
            l.v213 = (l.v887.wrapping_add(1_i64));
            let _ = (((l.v887.wrapping_add(1_i64)).wrapping_add(8_i64)).wrapping_sub(1_i64));
            return Some(1076);
        }
        1076 => {
            l.v212 = l.v213;
            return Some(1077);
        }
        1077 => {
            return Some(1082);
        }
        1078 => {
            return Some(if (((l.v887.wrapping_add(1_i64)) == 0_i64) && (((l.v887.wrapping_add(1_i64)).wrapping_add(16_i64)) != 0_i64)) { 1079 } else { 1081 });
        }
        1079 => {
            l.v213 = (l.v887.wrapping_add(1_i64));
            let _ = free(&[((l.v887.wrapping_add(1_i64)).wrapping_add(8_i64))]);
            return Some(1076);
        }
        _ => None,
    }
}

// split-helper 28/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=1080..1120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part27(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1080 => {
            return Some(1081);
        }
        1081 => {
            return Some(1082);
        }
        1082 => {
            let _ = free(&[l.v212]);
            return Some(1083);
        }
        1083 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 2_i64);
            l.v1107 = ((((((l.v1107 as i64) >> 32) << 32) | ((2_i64 as u32) as i64))) as i128);
            let _ = ((((l.v1108.wrapping_add(2_i64)) as u32) as i64), 2_i64);
            let _ = ((((l.v1110.wrapping_add(0_i64)) as u32) as i64), 2_i64);
            let _ = ((((l.v1111.wrapping_add(1_i64)) as u32) as i64), 2_i64);
            l.v1114 = (((((l.v1114 as i64) >> 32) << 32) | ((2_i64 as u32) as i64)));
            l.v1117 = (((((l.v1117 as i64) >> 32) << 32) | ((2_i64 as u32) as i64)));
            l.v1121 = (((((l.v1121 as i64) >> 32) << 32) | ((2_i64 as u32) as i64)));
            l.v1123 = (((((l.v1123 as i64) >> 32) << 32) | ((2_i64 as u32) as i64)));
            l.v1125 = ((((((l.v1125 as i64) >> 32) << 32) | ((2_i64 as u32) as i64))) as i128);
            let _ = (DWORD2(&[(l.v1127 as i64)]), 2_i64);
            l.v1130 = (((((l.v1130 as i64) >> 32) << 32) | ((2_i64 as u32) as i64)));
            l.v667 = l.v207;
            return Some(if (l.v207 == 0_i64) { 1084 } else { 1086 });
        }
        1084 => {
            return Some(1358);
        }
        1085 => {
            return Some(1086);
        }
        1086 => {
            l.v215 = ((_mm_load_si128(&[(l.v679 as i64)]).wrapping_add(0_i64)) as u64);
            l.v216 = l.v207;
            return Some(1087);
        }
        1087 => {
            l.v217 = (l.v216.wrapping_add(360_i64));
            let _ = ((l.v666 as i64), (l.v216.wrapping_add(313_i64)));
            l.v218 = (3_i64.wrapping_mul((8_i64.wrapping_mul((l.v666 as i64)))));
            l.v219 = -1_i64;
            return Some(1088);
        }
        1088 => {
            return Some(if (l.v218 == 0_i64) { 1089 } else { 1095 });
        }
        1089 => {
            l.v219 = (l.v666 as i64);
            return Some(1090);
        }
        1090 => {
            l.v224 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v224 as i64) != 0_i64) { 1091 } else { 1093 });
        }
        1091 => {
            return Some(1358);
        }
        1092 => {
            return Some(1093);
        }
        1093 => {
            l.v216 = (l.v216.wrapping_add(((8_i64.wrapping_mul(l.v219)).wrapping_add(632_i64))));
            return Some(1087);
        }
        1094 => {
            return Some(1095);
        }
        1095 => {
            let _ = (0_i64, (l.v217.wrapping_add(24_i64)));
            l.v220 = ((l.v217.wrapping_add(16_i64)) as u64);
            l.v221 = (((l.v663 as i64).wrapping_add(0_i64)).wrapping_sub((l.v220 as i64)));
            return Some(if (((l.v663 as i64).wrapping_add(0_i64)) < (l.v220 as i64)) { 1096 } else { 1097 });
        }
        1096 => {
            l.v220 = (((l.v663 as i64).wrapping_add(0_i64)) as u64);
            return Some(1097);
        }
        1097 => {
            l.v222 = (memcmp(&[l.v661, (l.v217.wrapping_add(8_i64)), (l.v220 as i64)]) as i32);
            return Some(if ((l.v222 as i64) != 0_i64) { 1098 } else { 1099 });
        }
        1098 => {
            l.v221 = (l.v222 as i64);
            return Some(1099);
        }
        1099 => {
            l.v223 = (((if (l.v221 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v221 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v219 = (l.v219 as i64).wrapping_add(1_i64) as i64;
            l.v218 = (l.v218 as i64).wrapping_sub(24_i64);
            l.v217 = 0_i64;
            return Some(if ((l.v223 as i64) == 1_i64) { 1088 } else { 1100 });
        }
        1100 => {
            return Some(if ((l.v223 as i64) != 0_i64) { 1101 } else { 1103 });
        }
        1101 => {
            return Some(1090);
        }
        1102 => {
            return Some(1103);
        }
        1103 => {
            l.v225 = (32_i64.wrapping_mul(l.v219));
            return Some(if ((l.v216.wrapping_add(l.v225)) != 5_i64) { 1104 } else { 1106 });
        }
        1104 => {
            return Some(1358);
        }
        1105 => {
            return Some(1106);
        }
        1106 => {
            l.v226 = (l.v216.wrapping_add(l.v225));
            l.v227 = ((l.v226.wrapping_add(8_i64)) as u64);
            return Some(if ((l.v227 as i64) == 0_i64) { 1107 } else { 1109 });
        }
        1107 => {
            return Some(1358);
        }
        1108 => {
            return Some(1109);
        }
        1109 => {
            let _ = ((l.v671 as i64), (l.v226.wrapping_add(24_i64)));
            return Some(if ((l.v671 as i64) == 0_i64) { 1110 } else { 1112 });
        }
        1110 => {
            return Some(1358);
        }
        1111 => {
            return Some(1112);
        }
        1112 => {
            l.v228 = ((l.v226.wrapping_add(16_i64)) as u64);
            let _ = (0_i64, 0_i64);
            return Some(1113);
        }
        1113 => {
            return Some(if (2_i64 != 0_i64) { 1114 } else { 1357 });
        }
        1114 => {
            return Some(if (0_i64 != 0_i64) { 1115 } else { 1120 });
        }
        1115 => {
            return Some(if ((l.v228 as i64) >= (0_i64.wrapping_add(626_i64))) { 1116 } else { 1118 });
        }
        1116 => {
            return Some(1134);
        }
        1117 => {
            return Some(1118);
        }
        1118 => {
            return Some(1146);
        }
        1119 => {
            return Some(1120);
        }
        _ => None,
    }
}

// split-helper 29/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=1120..1160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part28(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1120 => {
            return Some(if ((l.v228 as i64) != 0_i64) { 1121 } else { 1131 });
        }
        1121 => {
            let _ = (0_i64, (l.v227 as i64));
            return Some(if (((l.v228 as i64) & 7_i64) != 0_i64) { 1122 } else { 1125 });
        }
        1122 => {
            l.v231 = 0_i64;
            return Some(1123);
        }
        1123 => {
            let _ = (0_i64, (0_i64.wrapping_add(632_i64)));
            l.v231 = (l.v231 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.v228 as i64) & 7_i64) != l.v231) { 1123 } else { 1124 });
        }
        1124 => {
            l.v232 = (((l.v228 as i64).wrapping_sub(l.v231)) as u64);
            return Some(1126);
        }
        1125 => {
            l.v232 = ((l.v228 as i64) as u64);
            return Some(1126);
        }
        1126 => {
            return Some(if ((l.v228 as i64) >= 8_i64) { 1127 } else { 1130 });
        }
        1127 => {
            return Some(1128);
        }
        1128 => {
            let _ = (0_i64, ((((((((0_i64.wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)));
            l.v232 = ((l.v232 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v232 as i64) != 0_i64) { 1128 } else { 1129 });
        }
        1129 => {
            return Some(1130);
        }
        1130 => {
            return Some(1132);
        }
        1131 => {
            let _ = (0_i64, (l.v227 as i64));
            return Some(1132);
        }
        1132 => {
            l.v227 = (0_i64 as u64);
            l.v228 = (0_i64 as u64);
            return Some(if ((0_i64.wrapping_add(626_i64)) == 0_i64) { 1133 } else { 1145 });
        }
        1133 => {
            return Some(1134);
        }
        1134 => {
            return Some(1135);
        }
        1135 => {
            return Some(if true { 1136 } else { 1143 });
        }
        1136 => {
            l.v229 = (0_i64.wrapping_add(352_i64));
            return Some(if (l.v229 == 0_i64) { 1137 } else { 1139 });
        }
        1137 => {
            return Some(1143);
        }
        1138 => {
            return Some(1139);
        }
        1139 => {
            l.v227 = (l.v227 as i64).wrapping_add(1_i64) as u64;
            l.v230 = ((0_i64.wrapping_add(624_i64)) as u64);
            let _ = (0_i64, (0_i64.wrapping_add(352_i64)));
            return Some(if ((l.v230 as i64) < (l.v229.wrapping_add(626_i64))) { 1140 } else { 1142 });
        }
        1140 => {
            return Some(1147);
        }
        1141 => {
            return Some(1142);
        }
        1142 => {
            return Some(1135);
        }
        1143 => {
            return Some(1144);
        }
        1144 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(1145);
        }
        1145 => {
            return Some(1146);
        }
        1146 => {
            l.v229 = 0_i64;
            l.v230 = ((l.v228 as i64) as u64);
            return Some(1147);
        }
        1147 => {
            return Some(if ((l.v227 as i64) != 0_i64) { 1148 } else { 1162 });
        }
        1148 => {
            l.v233 = (l.v229.wrapping_add(((8_i64.wrapping_mul((l.v230 as i64))).wrapping_add(640_i64))));
            return Some(if (((l.v227 as i64) & 7_i64) != 0_i64) { 1149 } else { 1157 });
        }
        1149 => {
            l.v234 = 0_i64;
            return Some(1150);
        }
        1150 => {
            let _ = (0_i64, l.v233);
            l.v233 = (l.v233.wrapping_add(632_i64));
            l.v234 = (l.v234 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.v227 as i64) & 7_i64) != l.v234) { 1150 } else { 1151 });
        }
        1151 => {
            l.v235 = (((l.v227 as i64).wrapping_sub(l.v234)) as u64);
            return Some(if ((l.v227 as i64) >= 8_i64) { 1152 } else { 1156 });
        }
        1152 => {
            return Some(1153);
        }
        1153 => {
            return Some(1154);
        }
        1154 => {
            let _ = (0_i64, (((((((l.v233.wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)).wrapping_add(632_i64)));
            l.v233 = (0_i64.wrapping_add(632_i64));
            l.v235 = ((l.v235 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v235 as i64) != 0_i64) { 1153 } else { 1155 });
        }
        1155 => {
            return Some(1156);
        }
        1156 => {
            return Some(1161);
        }
        1157 => {
            l.v235 = ((l.v227 as i64) as u64);
            return Some(if ((l.v227 as i64) >= 8_i64) { 1158 } else { 1160 });
        }
        1158 => {
            return Some(1154);
        }
        1159 => {
            return Some(1160);
        }
        _ => None,
    }
}

// split-helper 30/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=1160..1200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part29(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1160 => {
            return Some(1161);
        }
        1161 => {
            l.v228 = (0_i64 as u64);
            return Some(1163);
        }
        1162 => {
            l.v228 = (((l.v230 as i64).wrapping_add(1_i64)) as u64);
            let _ = (0_i64, l.v229);
            return Some(1163);
        }
        1163 => {
            l.v236 = l.v226;
            let _ = ((l.v666 as i64), (l.v228 as i64));
            l.v226 = (l.v229.wrapping_add(((24_i64.wrapping_mul((l.v230 as i64))).wrapping_add(368_i64))));
            return Some(match (l.v229.wrapping_add(((24_i64.wrapping_mul((l.v230 as i64))).wrapping_add(376_i64)))) {
                4_i64 => 1165, /* unrecovered variant at 0x5c6690 */
                5_i64 => 1170, /* unrecovered variant at 0x5c6690 */
                6_i64 => 1175, /* unrecovered variant at 0x5c6690 */
                7_i64 => 1180, /* unrecovered variant at 0x5c6690 */
                8_i64 => 1181, /* unrecovered variant at 0x5c6690 */
                13_i64 => 1182, /* unrecovered variant at 0x5c6690 */
                14_i64 => 1183, /* unrecovered variant at 0x5c6690 */
                15_i64 => 1184, /* unrecovered variant at 0x5c6690 */
                9_i64 => 1186, /* unrecovered variant at 0x5c6690 */
                10_i64 => 1188, /* unrecovered variant at 0x5c6690 */
                11_i64 => 1190, /* unrecovered variant at 0x5c6690 */
                12_i64 => 1192, /* unrecovered variant at 0x5c6690 */
                16_i64 => 1194, /* unrecovered variant at 0x5c6690 */
                _ => 1199, /* unrecovered default arm at 0x5c6690 */
            });
        }
        1164 => {
            return Some(1165);
        }
        1165 => {
            l.v237 = (bcmp(&[0_i64, (l.v229.wrapping_add(((24_i64.wrapping_mul((l.v230 as i64))).wrapping_add(368_i64)))), 4_i64]) as i32);
            l.v238 = (l.v1107 as i64);
            return Some(if ((l.v237 as i64) == 0_i64) { 1166 } else { 1168 });
        }
        1166 => {
            return Some(1205);
        }
        1167 => {
            return Some(1168);
        }
        1168 => {
            l.v239 = (bcmp(&[0_i64, l.v226, 4_i64]) as i32);
            l.v238 = (l.v1111.wrapping_add(1_i64));
            return Some(1201);
        }
        1169 => {
            return Some(1170);
        }
        1170 => {
            l.v240 = (bcmp(&[0_i64, (l.v229.wrapping_add(((24_i64.wrapping_mul((l.v230 as i64))).wrapping_add(368_i64)))), 5_i64]) as i32);
            l.v238 = l.v1110;
            return Some(if ((l.v240 as i64) == 0_i64) { 1171 } else { 1173 });
        }
        1171 => {
            return Some(1205);
        }
        1172 => {
            return Some(1173);
        }
        1173 => {
            l.v239 = (bcmp(&[0_i64, l.v226, 5_i64]) as i32);
            l.v238 = l.v1114;
            return Some(1201);
        }
        1174 => {
            return Some(1175);
        }
        1175 => {
            l.v242 = (bcmp(&[0_i64, (l.v229.wrapping_add(((24_i64.wrapping_mul((l.v230 as i64))).wrapping_add(368_i64)))), 6_i64]) as i32);
            l.v238 = 0_i64;
            return Some(if ((l.v242 as i64) == 0_i64) { 1176 } else { 1178 });
        }
        1176 => {
            return Some(1205);
        }
        1177 => {
            return Some(1178);
        }
        1178 => {
            l.v239 = (bcmp(&[0_i64, l.v226, 6_i64]) as i32);
            l.v238 = (l.v1108.wrapping_add(2_i64));
            return Some(1201);
        }
        1179 => {
            return Some(1180);
        }
        1180 => {
            return Some(1181);
        }
        1181 => {
            return Some(1182);
        }
        1182 => {
            return Some(1183);
        }
        1183 => {
            return Some(1184);
        }
        1184 => {
            return Some(1351);
        }
        1185 => {
            return Some(1186);
        }
        1186 => {
            l.v239 = (bcmp(&[("tapToJumpcont_overflow when adding durationsplayerListvoiceChatshoulder_top_leftshoulder_top_rightshoul\" \"der_bottom_leftshoulder_bottom_rightstick_button_leftstick_button_rightd_pad_downd_pad_leftd_pad_right".as_ptr() as i64), (l.v229.wrapping_add(((24_i64.wrapping_mul((l.v230 as i64))).wrapping_add(368_i64)))), 9_i64]) as i32);
            l.v238 = ((l.v1127 as i64).wrapping_add(1_i64));
            return Some(1201);
        }
        1187 => {
            return Some(1188);
        }
        1188 => {
            l.v239 = (bcmp(&[("backToMenutapToJumpcont_overflow when adding durationsplayerListvoiceChatshoulder_top_leftshoulder_top_\" \"rightshoulder_bottom_leftshoulder_bottom_rightstick_button_leftstick_button_rightd_pad_downd_pad_leftd_pad_right".as_ptr() as i64), (l.v229.wrapping_add(((24_i64.wrapping_mul((l.v230 as i64))).wrapping_add(368_i64)))), 10_i64]) as i32);
            l.v238 = (l.v1125 as i64);
            return Some(1201);
        }
        1189 => {
            return Some(1190);
        }
        1190 => {
            l.v239 = (bcmp(&[("aimJoyStickbackToMenutapToJumpcont_overflow when adding durationsplayerListvoiceChatshoulder_top_leftsh\" \"oulder_top_rightshoulder_bottom_leftshoulder_bottom_rightstick_button_leftstick_button_rightd_pad_downd\" \"_pad_leftd_pad_right".as_ptr() as i64), (l.v229.wrapping_add(((24_i64.wrapping_mul((l.v230 as i64))).wrapping_add(368_i64)))), 11_i64]) as i32);
            l.v238 = l.v1123;
            return Some(1201);
        }
        1191 => {
            return Some(1192);
        }
        1192 => {
            l.v239 = (bcmp(&[("shootWhenAimaimJoyStickbackToMenutapToJumpcont_overflow when adding durationsplayerListvoiceChatshoulde\" \"r_top_leftshoulder_top_rightshoulder_bottom_leftshoulder_bottom_rightstick_button_leftstick_button_righ\" \"td_pad_downd_pad_leftd_pad_right".as_ptr() as i64), (l.v229.wrapping_add(((24_i64.wrapping_mul((l.v230 as i64))).wrapping_add(368_i64)))), 12_i64]) as i32);
            l.v238 = l.v1117;
            return Some(1201);
        }
        1193 => {
            return Some(1194);
        }
        1194 => {
            l.v241 = (bcmp(&[0_i64, (l.v229.wrapping_add(((24_i64.wrapping_mul((l.v230 as i64))).wrapping_add(368_i64)))), 16_i64]) as i32);
            l.v238 = l.v1121;
            return Some(if ((l.v241 as i64) == 0_i64) { 1195 } else { 1197 });
        }
        1195 => {
            return Some(1205);
        }
        1196 => {
            return Some(1197);
        }
        1197 => {
            l.v239 = (bcmp(&[0_i64, l.v226, 16_i64]) as i32);
            l.v238 = l.v1130;
            return Some(1201);
        }
        1198 => {
            return Some(1199);
        }
        1199 => {
            l.v226 = l.v236;
            return Some(1352);
        }
        _ => None,
    }
}

// split-helper 31/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=1200..1240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part30(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1200 => {
            return Some(1201);
        }
        1201 => {
            return Some(if ((l.v239 as i64) != 0_i64) { 1202 } else { 1204 });
        }
        1202 => {
            return Some(1351);
        }
        1203 => {
            return Some(1204);
        }
        1204 => {
            return Some(1205);
        }
        1205 => {
            l.v243 = (32_i64.wrapping_mul((l.v230 as i64)));
            return Some(if (((l.v229.wrapping_add(l.v243)) != 5_i64) || ({ let _ = ({ l.v244 = (l.v243.wrapping_add(l.v229)); (l.v244 as i64) }); (({ l.v245 = (l.v244.wrapping_add(8_i64)); (l.v245 as i64) }) == 0_i64) })) { 1206 } else { 1208 });
        }
        1206 => {
            let _ = (((((l.v670 as i64).wrapping_add(0_i64)) as u32) as i64), 2_i64);
            return Some(1350);
        }
        1207 => {
            return Some(1208);
        }
        1208 => {
            let _ = (((((l.v670 as i64).wrapping_add(0_i64)) as u32) as i64), 2_i64);
            l.v669 = l.v238;
            l.v246 = (l.v244.wrapping_add(16_i64));
            return Some(1209);
        }
        1209 => {
            l.v247 = (l.v245.wrapping_add(180_i64));
            l.v665 = l.v245;
            l.v668 = (l.v245.wrapping_add(313_i64));
            l.v248 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v668))));
            l.v226 = -1_i64;
            return Some(1210);
        }
        1210 => {
            return Some(if (l.v248 == 0_i64) { 1211 } else { 1217 });
        }
        1211 => {
            l.v226 = l.v668;
            return Some(1212);
        }
        1212 => {
            l.v238 = l.v669;
            l.v224 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v224 as i64) != 0_i64) { 1213 } else { 1215 });
        }
        1213 => {
            return Some(1350);
        }
        1214 => {
            return Some(1215);
        }
        1215 => {
            l.v245 = (l.v665.wrapping_add(((8_i64.wrapping_mul(l.v226)).wrapping_add(632_i64))));
            return Some(1209);
        }
        1216 => {
            return Some(1217);
        }
        1217 => {
            l.v249 = (l.v247.wrapping_add(12_i64));
            l.v250 = ((l.v247.wrapping_add(2_i64)) as u64);
            l.v251 = (((l.v250 as i64).wrapping_sub(3_i64)) as u64);
            return Some(if ((l.v250 as i64) >= 3_i64) { 1218 } else { 1219 });
        }
        1218 => {
            l.v250 = (3_i64 as u64);
            return Some(1219);
        }
        1219 => {
            l.v252 = ((l.v251 as i64).wrapping_neg());
            l.v253 = (memcmp(&[0_i64, (l.v247.wrapping_add(1_i64)), (l.v250 as i64)]) as i32);
            return Some(if ((l.v253 as i64) != 0_i64) { 1220 } else { 1221 });
        }
        1220 => {
            l.v252 = (l.v253 as i64);
            return Some(1221);
        }
        1221 => {
            l.v254 = (((if (l.v252 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v252 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v226 = (l.v226 as i64).wrapping_add(1_i64) as i64;
            l.v248 = (l.v248 as i64).wrapping_sub(24_i64);
            l.v247 = l.v249;
            return Some(if ((l.v254 as i64) == 1_i64) { 1210 } else { 1222 });
        }
        1222 => {
            return Some(if ((l.v254 as i64) != 0_i64) { 1223 } else { 1225 });
        }
        1223 => {
            return Some(1212);
        }
        1224 => {
            return Some(1225);
        }
        1225 => {
            l.v226 = (l.v226 as i64).wrapping_mul(32_i64);
            l.v238 = l.v669;
            return Some(if ((l.v665.wrapping_add(l.v226)) != 5_i64) { 1226 } else { 1228 });
        }
        1226 => {
            return Some(1350);
        }
        1227 => {
            return Some(1228);
        }
        1228 => {
            l.v255 = (l.v665.wrapping_add((l.v226.wrapping_add(8_i64))));
            l.v680 = (((((l.v680 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(if (l.v255 == 0_i64) { 1229 } else { 1231 });
        }
        1229 => {
            l.v672 = ((((((l.v672 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as f64);
            let _ = (((((l.v670 as i64).wrapping_add(0_i64)) as u32) as i64), 0_i64);
            let _ = (((l.v686 as i64).wrapping_add(0_i64)), 0_i64);
            return Some(1350);
        }
        1230 => {
            return Some(1231);
        }
        1231 => {
            l.v256 = (l.v665.wrapping_add((l.v226.wrapping_add(16_i64))));
            l.v676 = l.v256;
            l.v665 = l.v255;
            l.v257 = l.v255;
            return Some(1232);
        }
        1232 => {
            l.v258 = (l.v257.wrapping_add(360_i64));
            let _ = (((l.v670 as i64).wrapping_add(0_i64)), l.v257);
            l.v668 = (l.v257.wrapping_add(626_i64));
            l.v259 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v668))));
            l.v260 = -1_i64;
            return Some(1233);
        }
        1233 => {
            return Some(if (l.v259 == 0_i64) { 1234 } else { 1241 });
        }
        1234 => {
            l.v260 = l.v668;
            return Some(1235);
        }
        1235 => {
            l.v224 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (!((l.v224 as i64) != 0_i64)) { 1236 } else { 1238 });
        }
        1236 => {
            l.v257 = (((l.v670 as i64).wrapping_add(0_i64)).wrapping_add(((8_i64.wrapping_mul(l.v260)).wrapping_add(632_i64))));
            return Some(1232);
        }
        1237 => {
            return Some(1238);
        }
        1238 => {
            return Some(1239);
        }
        1239 => {
            let _ = (((((l.v670 as i64).wrapping_add(0_i64)) as u32) as i64), 0_i64);
            return Some(1259);
        }
        _ => None,
    }
}

// split-helper 32/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=1240..1280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part31(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1240 => {
            return Some(1241);
        }
        1241 => {
            l.v261 = (l.v258.wrapping_add(24_i64));
            l.v262 = ((l.v258.wrapping_add(16_i64)) as u64);
            l.v263 = (((l.v262 as i64).wrapping_sub(3_i64)) as u64);
            return Some(if ((l.v262 as i64) >= 3_i64) { 1242 } else { 1243 });
        }
        1242 => {
            l.v262 = (3_i64 as u64);
            return Some(1243);
        }
        1243 => {
            l.v264 = ((l.v263 as i64).wrapping_neg());
            l.v265 = (memcmp(&[0_i64, (l.v258.wrapping_add(8_i64)), (l.v262 as i64)]) as i32);
            return Some(if ((l.v265 as i64) != 0_i64) { 1244 } else { 1245 });
        }
        1244 => {
            l.v264 = (l.v265 as i64);
            return Some(1245);
        }
        1245 => {
            l.v266 = (((if (l.v264 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v264 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v260 = (l.v260 as i64).wrapping_add(1_i64) as i64;
            l.v259 = (l.v259 as i64).wrapping_sub(24_i64);
            l.v258 = l.v261;
            return Some(if ((l.v266 as i64) == 1_i64) { 1233 } else { 1246 });
        }
        1246 => {
            return Some(if ((l.v266 as i64) != 0_i64) { 1247 } else { 1249 });
        }
        1247 => {
            return Some(1235);
        }
        1248 => {
            return Some(1249);
        }
        1249 => {
            l.v267 = (32_i64.wrapping_mul(l.v260));
            return Some(if ((((l.v670 as i64).wrapping_add(0_i64)).wrapping_add(l.v267)) != 2_i64) { 1250 } else { 1252 });
        }
        1250 => {
            return Some(1239);
        }
        1251 => {
            return Some(1252);
        }
        1252 => {
            l.v268 = (l.v267.wrapping_add(((l.v670 as i64).wrapping_add(0_i64))));
            l.v269 = (l.v267.wrapping_add((((l.v670 as i64).wrapping_add(0_i64)).wrapping_add(8_i64))));
            return Some(if (l.v269 == 2_i64) { 1253 } else { 1254 });
        }
        1253 => {
            l.v270 = ((l.v268.wrapping_add(16_i64)) as f64);
            return Some(1258);
        }
        1254 => {
            return Some(if (l.v269 == 1_i64) { 1255 } else { 1256 });
        }
        1255 => {
            l.v270 = ((l.v268.wrapping_add(16_i64)) as f64);
            return Some(1257);
        }
        1256 => {
            l.v271 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v268.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v270 = (((_mm_unpackhi_pd(&[(l.v271 as i64), (l.v271 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v271 as i64).wrapping_add(0_i64)))) as f64);
            return Some(1257);
        }
        1257 => {
            return Some(1258);
        }
        1258 => {
            l.v272 = ((l.v270 as i64) as f32);
            let _ = (l.v693, (l.v272 as i64));
            let _ = (((((l.v670 as i64).wrapping_add(0_i64)) as u32) as i64), 1_i64);
            return Some(1259);
        }
        1259 => {
            l.v273 = l.v676;
            l.v274 = l.v665;
            return Some(1260);
        }
        1260 => {
            return Some(if (2_i64 != 0_i64) { 1261 } else { 1272 });
        }
        1261 => {
            l.v275 = (l.v274.wrapping_add(360_i64));
            l.v668 = l.v274;
            let _ = (((l.v686 as i64).wrapping_add(0_i64)), (l.v274.wrapping_add(313_i64)));
            l.v276 = (3_i64.wrapping_mul((8_i64.wrapping_mul(((l.v686 as i64).wrapping_add(0_i64))))));
            l.v277 = -1_i64;
            return Some(1262);
        }
        1262 => {
            return Some(if (l.v276 == 0_i64) { 1263 } else { 1270 });
        }
        1263 => {
            l.v277 = ((l.v686 as i64).wrapping_add(0_i64));
            return Some(1264);
        }
        1264 => {
            l.v224 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (!((l.v224 as i64) != 0_i64)) { 1265 } else { 1267 });
        }
        1265 => {
            l.v274 = (l.v668.wrapping_add(((8_i64.wrapping_mul(l.v277)).wrapping_add(632_i64))));
            return Some(1260);
        }
        1266 => {
            return Some(1267);
        }
        1267 => {
            return Some(1268);
        }
        1268 => {
            let _ = (((l.v686 as i64).wrapping_add(0_i64)), 0_i64);
            return Some(1292);
        }
        1269 => {
            return Some(1270);
        }
        1270 => {
            return Some(1272);
        }
        1271 => {
            return Some(1260);
        }
        1272 => {
            l.v278 = (l.v275.wrapping_add(24_i64));
            l.v279 = ((l.v275.wrapping_add(2_i64)) as u64);
            l.v280 = (((l.v279 as i64).wrapping_sub(5_i64)) as u64);
            return Some(if ((l.v279 as i64) >= 5_i64) { 1273 } else { 1274 });
        }
        1273 => {
            l.v279 = (5_i64 as u64);
            return Some(1274);
        }
        1274 => {
            l.v281 = ((l.v280 as i64).wrapping_neg());
            l.v282 = (memcmp(&[0_i64, (l.v275.wrapping_add(1_i64)), (l.v279 as i64)]) as i32);
            return Some(if ((l.v282 as i64) != 0_i64) { 1275 } else { 1276 });
        }
        1275 => {
            l.v281 = (l.v282 as i64);
            return Some(1276);
        }
        1276 => {
            l.v283 = (((if (l.v281 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v281 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v277 = (l.v277 as i64).wrapping_add(1_i64) as i64;
            l.v276 = (l.v276 as i64).wrapping_sub(24_i64);
            l.v275 = l.v278;
            return Some(if ((l.v283 as i64) == 1_i64) { 1277 } else { 1279 });
        }
        1277 => {
            return Some(1262);
        }
        1278 => {
            return Some(1279);
        }
        1279 => {
            return Some(if ((l.v283 as i64) != 0_i64) { 1280 } else { 1282 });
        }
        _ => None,
    }
}

// split-helper 33/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=1280..1320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part32(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1280 => {
            return Some(1264);
        }
        1281 => {
            return Some(1282);
        }
        1282 => {
            l.v284 = (32_i64.wrapping_mul(l.v277));
            return Some(if ((l.v668.wrapping_add(l.v284)) != 2_i64) { 1283 } else { 1285 });
        }
        1283 => {
            return Some(1268);
        }
        1284 => {
            return Some(1285);
        }
        1285 => {
            l.v285 = (l.v284.wrapping_add(l.v668));
            l.v286 = (l.v284.wrapping_add((l.v668.wrapping_add(8_i64))));
            return Some(if (l.v286 == 2_i64) { 1286 } else { 1287 });
        }
        1286 => {
            l.v287 = ((l.v285.wrapping_add(16_i64)) as f64);
            return Some(1291);
        }
        1287 => {
            return Some(if (l.v286 == 1_i64) { 1288 } else { 1289 });
        }
        1288 => {
            l.v287 = ((l.v285.wrapping_add(16_i64)) as f64);
            return Some(1290);
        }
        1289 => {
            l.v288 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v285.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v287 = (((_mm_unpackhi_pd(&[(l.v288 as i64), (l.v288 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v288 as i64).wrapping_add(0_i64)))) as f64);
            return Some(1290);
        }
        1290 => {
            return Some(1291);
        }
        1291 => {
            l.v289 = ((l.v287 as i64) as f32);
            let _ = ((l.v711 as i64), (l.v289 as i64));
            let _ = (((l.v686 as i64).wrapping_add(0_i64)), 1_i64);
            return Some(1292);
        }
        1292 => {
            l.v290 = l.v676;
            l.v291 = l.v665;
            return Some(1293);
        }
        1293 => {
            return Some(if (2_i64 != 0_i64) { 1294 } else { 1305 });
        }
        1294 => {
            l.v292 = (l.v291.wrapping_add(360_i64));
            l.v668 = l.v291;
            let _ = ((l.v672 as i64), (l.v291.wrapping_add(313_i64)));
            l.v293 = (3_i64.wrapping_mul((8_i64.wrapping_mul((((l.v672 as i64) as u32) as i64)))));
            l.v294 = -1_i64;
            return Some(1295);
        }
        1295 => {
            return Some(if (l.v293 == 0_i64) { 1296 } else { 1303 });
        }
        1296 => {
            l.v294 = (l.v672 as i64);
            return Some(1297);
        }
        1297 => {
            l.v224 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (!((l.v224 as i64) != 0_i64)) { 1298 } else { 1300 });
        }
        1298 => {
            l.v291 = (l.v668.wrapping_add(((8_i64.wrapping_mul(l.v294)).wrapping_add(632_i64))));
            return Some(1293);
        }
        1299 => {
            return Some(1300);
        }
        1300 => {
            return Some(1301);
        }
        1301 => {
            l.v672 = ((((((l.v672 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as f64);
            l.v304 = l.v665;
            return Some(1325);
        }
        1302 => {
            return Some(1303);
        }
        1303 => {
            return Some(1305);
        }
        1304 => {
            return Some(1293);
        }
        1305 => {
            l.v295 = (l.v292.wrapping_add(24_i64));
            l.v296 = ((l.v292.wrapping_add(2_i64)) as u64);
            l.v297 = (((l.v296 as i64).wrapping_sub(6_i64)) as u64);
            return Some(if ((l.v296 as i64) >= 6_i64) { 1306 } else { 1307 });
        }
        1306 => {
            l.v296 = (6_i64 as u64);
            return Some(1307);
        }
        1307 => {
            l.v298 = ((l.v297 as i64).wrapping_neg());
            l.v299 = (memcmp(&[0_i64, (l.v292.wrapping_add(1_i64)), (l.v296 as i64)]) as i32);
            return Some(if ((l.v299 as i64) != 0_i64) { 1308 } else { 1309 });
        }
        1308 => {
            l.v298 = (l.v299 as i64);
            return Some(1309);
        }
        1309 => {
            l.v300 = (((if (l.v298 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v298 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v294 = (l.v294 as i64).wrapping_add(1_i64) as i64;
            l.v293 = (l.v293 as i64).wrapping_sub(24_i64);
            l.v292 = l.v295;
            return Some(if ((l.v300 as i64) == 1_i64) { 1310 } else { 1312 });
        }
        1310 => {
            return Some(1295);
        }
        1311 => {
            return Some(1312);
        }
        1312 => {
            return Some(if ((l.v300 as i64) != 0_i64) { 1313 } else { 1315 });
        }
        1313 => {
            return Some(1297);
        }
        1314 => {
            return Some(1315);
        }
        1315 => {
            l.v301 = (32_i64.wrapping_mul(l.v294));
            return Some(if ((l.v668.wrapping_add(l.v301)) != 2_i64) { 1316 } else { 1318 });
        }
        1316 => {
            return Some(1301);
        }
        1317 => {
            return Some(1318);
        }
        1318 => {
            l.v302 = (l.v301.wrapping_add(l.v668));
            l.v303 = (l.v301.wrapping_add((l.v668.wrapping_add(8_i64))));
            l.v304 = l.v665;
            return Some(if (l.v303 == 2_i64) { 1319 } else { 1320 });
        }
        1319 => {
            l.v305 = ((l.v302.wrapping_add(16_i64)) as f64);
            return Some(1324);
        }
        _ => None,
    }
}

// split-helper 34/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=1320..1360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part33(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1320 => {
            return Some(if (l.v303 == 1_i64) { 1321 } else { 1322 });
        }
        1321 => {
            l.v305 = ((l.v302.wrapping_add(16_i64)) as f64);
            return Some(1323);
        }
        1322 => {
            l.v306 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v302.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v305 = (((_mm_unpackhi_pd(&[(l.v306 as i64), (l.v306 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v306 as i64).wrapping_add(0_i64)))) as f64);
            return Some(1323);
        }
        1323 => {
            return Some(1324);
        }
        1324 => {
            l.v307 = ((l.v305 as i64) as f32);
            let _ = ((l.v685 as i64), (l.v307 as i64));
            l.v672 = ((((((l.v672 as i64) >> 32) << 32) | ((1_i64 as u32) as i64))) as f64);
            return Some(1325);
        }
        1325 => {
            l.v308 = (l.v304.wrapping_add(180_i64));
            l.v665 = l.v304;
            l.v309 = (l.v304.wrapping_add(313_i64));
            l.v310 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v309))));
            l.v226 = -1_i64;
            return Some(1326);
        }
        1326 => {
            return Some(if (l.v310 == 0_i64) { 1327 } else { 1333 });
        }
        1327 => {
            l.v226 = l.v309;
            return Some(1328);
        }
        1328 => {
            l.v238 = l.v669;
            l.v224 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v224 as i64) != 0_i64) { 1329 } else { 1331 });
        }
        1329 => {
            return Some(1350);
        }
        1330 => {
            return Some(1331);
        }
        1331 => {
            l.v304 = (l.v665.wrapping_add(((8_i64.wrapping_mul(l.v226)).wrapping_add(632_i64))));
            return Some(1325);
        }
        1332 => {
            return Some(1333);
        }
        1333 => {
            l.v311 = (l.v308.wrapping_add(12_i64));
            l.v312 = ((l.v308.wrapping_add(2_i64)) as u64);
            l.v313 = (((l.v312 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v312 as i64) >= 4_i64) { 1334 } else { 1335 });
        }
        1334 => {
            l.v312 = (4_i64 as u64);
            return Some(1335);
        }
        1335 => {
            l.v314 = ((l.v313 as i64).wrapping_neg());
            l.v315 = (memcmp(&[0_i64, (l.v308.wrapping_add(1_i64)), (l.v312 as i64)]) as i32);
            return Some(if ((l.v315 as i64) != 0_i64) { 1336 } else { 1337 });
        }
        1336 => {
            l.v314 = (l.v315 as i64);
            return Some(1337);
        }
        1337 => {
            l.v316 = (((if (l.v314 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v314 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v226 = (l.v226 as i64).wrapping_add(1_i64) as i64;
            l.v310 = (l.v310 as i64).wrapping_sub(24_i64);
            l.v308 = l.v311;
            return Some(if ((l.v316 as i64) == 1_i64) { 1326 } else { 1338 });
        }
        1338 => {
            return Some(if ((l.v316 as i64) != 0_i64) { 1339 } else { 1341 });
        }
        1339 => {
            return Some(1328);
        }
        1340 => {
            return Some(1341);
        }
        1341 => {
            l.v226 = (l.v226 as i64).wrapping_mul(32_i64);
            l.v238 = l.v669;
            return Some(if ((l.v665.wrapping_add(l.v226)) == 2_i64) { 1342 } else { 1349 });
        }
        1342 => {
            l.v317 = (l.v665.wrapping_add(l.v226));
            l.v318 = (l.v665.wrapping_add((l.v226.wrapping_add(8_i64))));
            return Some(if (l.v318 == 2_i64) { 1343 } else { 1344 });
        }
        1343 => {
            l.v319 = ((l.v317.wrapping_add(2_i64)) as f64);
            return Some(1348);
        }
        1344 => {
            return Some(if (l.v318 == 1_i64) { 1345 } else { 1346 });
        }
        1345 => {
            l.v319 = ((l.v317.wrapping_add(2_i64)) as f64);
            return Some(1347);
        }
        1346 => {
            l.v320 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v317.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v319 = (((_mm_unpackhi_pd(&[(l.v320 as i64), (l.v320 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v320 as i64).wrapping_add(0_i64)))) as f64);
            return Some(1347);
        }
        1347 => {
            return Some(1348);
        }
        1348 => {
            l.v321 = ((l.v319 as i64) as f32);
            let _ = (l.v676, (l.v321 as i64));
            l.v680 = (((((l.v680 as i64) >> 32) << 32) | ((1_i64 as u32) as i64)));
            return Some(1349);
        }
        1349 => {
            return Some(1350);
        }
        1350 => {
            let _ = (l.v238, ((((l.v670 as i64).wrapping_add(0_i64)) as u32) as i64));
            let _ = ((l.v238.wrapping_add(1_i64)), l.v693);
            let _ = ((l.v238.wrapping_add(2_i64)), ((l.v686 as i64).wrapping_add(0_i64)));
            let _ = ((l.v238.wrapping_add(3_i64)), ((l.v711 as i64).wrapping_add(0_i64)));
            let _ = ((l.v238.wrapping_add(4_i64)), (((l.v672 as i64) as u32) as i64));
            let _ = ((l.v238.wrapping_add(5_i64)), (l.v685 as i64));
            let _ = ((l.v238.wrapping_add(6_i64)), l.v680);
            let _ = ((l.v238.wrapping_add(7_i64)), _mm_cvtsi128_si32(&[_mm_cvtsi32_si128(&[l.v676])]));
            return Some(1351);
        }
        1351 => {
            l.v228 = ((l.v666 as i64) as u64);
            return Some(1352);
        }
        1352 => {
            l.v227 = (0_i64 as u64);
            let _ = ((l.v671 as i64), ((l.v671 as i64).wrapping_sub(1_i64)));
            return Some(if ((l.v671 as i64) != 0_i64) { 1353 } else { 1355 });
        }
        1353 => {
            return Some(1113);
        }
        1354 => {
            return Some(1355);
        }
        1355 => {
            return Some(1357);
        }
        1356 => {
            return Some(1113);
        }
        1357 => {
            return Some(1358);
        }
        1358 => {
            let _ = memcpy(&[(l.v978 as i64), 0_i64, 384_i64]);
            return Some(if (((l.v703 as i64).wrapping_add(0_i64)) == 0_i64) { 1359 } else { 1360 });
        }
        1359 => {
            let _ = free(&[l.v691]);
            return Some(1360);
        }
        _ => None,
    }
}

// split-helper 35/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=1360..1400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part34(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1a6b20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70a60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1360 => {
            let _ = memcpy(&[(l.v1104 as i64), (l.v978 as i64), 384_i64]);
            let _ = ((l.v745 as i64), 0_i64);
            let _ = (DWORD2(&[(l.v745 as i64)]), 0_i64);
            let _ = memset(&[l.v727, 0_i64, 33_i64]);
            let _ = memset(&[(0_i64.wrapping_add(3_i64)), 0_i64, 17_i64]);
            let _ = memset(&[(l.v887.wrapping_add(3_i64)), 0_i64, 32_i64]);
            let _ = ((l.v887.wrapping_add(4_i64)), 0_i64);
            let _ = ((l.v1097.wrapping_add(3_i64)), 0_i64);
            let _ = (((l.v1097.wrapping_add(2_i64)).wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v1097.wrapping_add(4_i64)), 0_i64);
            let _ = memset(&[(l.v869.wrapping_add(3_i64)), 0_i64, 32_i64]);
            let _ = ((l.v869.wrapping_add(4_i64)), 0_i64);
            let _ = (((l.v1102.wrapping_add(2_i64)).wrapping_add(6_i64)), 0_i64);
            let _ = ((l.v1102.wrapping_add(7_i64)), 0_i64);
            l.v199 = 0_i64;
            l.v3 = l.v681;
            l.v198 = (0_i64 as i128);
            return Some(1361);
        }
        1361 => {
            let _ = ((l.v979.wrapping_add(2_i64)), (l.v198 as i64));
            let _ = (l.v979, (l.v198 as i64));
            l.v978 = ((l.v198 as i64) as i128);
            l.v734 = ((l.v198 as i64) as i128);
            l.v844 = ((l.v198 as i64) as i128);
            let _ = ((l.v845 as i64), 0_i64);
            l.v322 = malloc(&[16_i64]);
            return Some(if (l.v322 == 0_i64) { 1362 } else { 1364 });
        }
        1362 => {
            return Some(392);
        }
        1363 => {
            return Some(1364);
        }
        1364 => {
            l.v323 = l.v322;
            let _ = ((l.v666 as i64), l.v199);
            l.v324 = malloc(&[2048_i64]);
            return Some(if (l.v324 == 0_i64) { 1365 } else { 1370 });
        }
        1365 => {
            return Some(1366);
        }
        1366 => {
            let _ = sub_16c973(&[8_i64, 2048_i64]);
            return Some(1367);
        }
        1367 => {
            let _ = sub_16c973(&[1_i64, l.v3]);
            return Some(1368);
        }
        1368 => {
            let _ = sub_16c973(&[1_i64, 0_i64]);
            return Some(44);
        }
        1369 => {
            return Some(1370);
        }
        1370 => {
            l.v325 = l.v324;
            let _ = ((l.v1470.wrapping_add(70_i64)), 4607182418800017408_i64);
            let _ = memcpy(&[l.v1469, l.v1506, 680_i64]);
            let _ = memcpy(&[l.v1470, (l.v1551 as i64), 560_i64]);
            let _ = ((l.v1470.wrapping_add(71_i64)), (l.v973 as i64));
            let _ = (0_i64, 0_i64);
            l.v1472 = ((l.v975 as i64) as i128);
            l.v1473 = (0_i64 as i32);
            l.v1474 = (0_i64 as i16);
            l.v1475 = (0_i64 as i8);
            l.v1476 = ((l.v973 as i64) as i128);
            let _ = (0_i64, 0_i64);
            l.v1478 = ((l.v975 as i64) as i128);
            l.v1479 = (0_i64 as i32);
            l.v1480 = (0_i64 as i16);
            l.v1481 = (0_i64 as i8);
            l.v1497 = (0_i64 as i8);
            let _ = ((0_i64.wrapping_add(0_i64)), 1_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v1107 as i64), 0_i64);
            let _ = ((l.v1108.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v1108.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v1109.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v1110.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v1110.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v1111.wrapping_add(1_i64)), 0_i64);
            l.v1112 = 0_i64;
            l.v1114 = 0_i64;
            let _ = (((l.v1115 as i64).wrapping_add(1_i64)), 0_i64);
            l.v1117 = 0_i64;
            l.v1119 = 0_i64;
            l.v1121 = 0_i64;
            let _ = (((l.v1122 as i64).wrapping_add(0_i64)), 0_i64);
            l.v1123 = 0_i64;
            let _ = ((l.v1124.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v1125 as i64), 0_i64);
            l.v1126 = 0_i64;
            let _ = (((l.v1127 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v1129 as i64), 0_i64);
            l.v1130 = 0_i64;
            let _ = (((l.v1131 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = (l.v1133, 0_i64);
            l.v1136 = 0_i64;
            l.v1137 = 0_i64;
            l.v1138 = 0_i64;
            l.v1139 = 0_i64;
            l.v1140 = 0_i64;
            l.v1141 = 0_i64;
            l.v1142 = 0_i64;
            l.v1143 = 0_i64;
            l.v1144 = 0_i64;
            l.v1145 = 0_i64;
            l.v1146 = 0_i64;
            l.v1147 = 0_i64;
            l.v1148 = 0_i64;
            l.v1149 = 0_i64;
            l.v1150 = 0_i64;
            l.v1151 = 0_i64;
            l.v1152 = 0_i64;
            l.v1153 = 0_i64;
            l.v1154 = 0_i64;
            l.v1155 = 0_i64;
            l.v1156 = 0_i64;
            l.v1157 = 0_i64;
            l.v1158 = 0_i64;
            l.v1159 = 0_i64;
            l.v1160 = 0_i64;
            l.v1161 = 0_i64;
            l.v1162 = 0_i64;
            l.v1163 = 0_i64;
            l.v1164 = 0_i64;
            l.v1165 = 0_i64;
            l.v1166 = 0_i64;
            l.v1167 = 0_i64;
            l.v1168 = 0_i64;
            l.v1169 = 0_i64;
            l.v1170 = 0_i64;
            l.v1171 = 0_i64;
            l.v1172 = 0_i64;
            l.v1173 = 0_i64;
            l.v1174 = 0_i64;
            l.v1175 = 1_i64;
            l.v1176 = 4607182418800017408_i64;
            l.v1177 = 0_i64;
            l.v1178 = 0_i64;
            l.v1179 = 0_i64;
            l.v1180 = 0_i64;
            l.v1181 = 0_i64;
            l.v1182 = 0_i64;
            l.v1183 = 0_i64;
            l.v1184 = 0_i64;
            l.v1185 = 0_i64;
            l.v1186 = 0_i64;
            l.v1187 = 0_i64;
            l.v1188 = 0_i64;
            l.v1189 = 0_i64;
            l.v1190 = 0_i64;
            l.v1191 = 0_i64;
            l.v1192 = 0_i64;
            l.v1193 = 0_i64;
            l.v1194 = 0_i64;
            l.v1195 = 0_i64;
            l.v1196 = 0_i64;
            l.v1197 = 0_i64;
            l.v1198 = 0_i64;
            l.v1199 = 0_i64;
            l.v1200 = 0_i64;
            l.v1201 = 0_i64;
            l.v1202 = 0_i64;
            l.v1203 = 0_i64;
            l.v1204 = 0_i64;
            l.v1205 = 0_i64;
            l.v1206 = 0_i64;
            l.v1207 = 0_i64;
            l.v1208 = 0_i64;
            l.v1209 = 0_i64;
            l.v1210 = 0_i64;
            l.v1211 = 0_i64;
            l.v1212 = 0_i64;
            l.v1213 = 0_i64;
            l.v1214 = 0_i64;
            l.v1215 = 0_i64;
            l.v1216 = 0_i64;
            l.v1217 = 0_i64;
            l.v1218 = 0_i64;
            l.v1219 = 0_i64;
            l.v1220 = 0_i64;
            l.v1221 = 0_i64;
            l.v1222 = 0_i64;
            l.v1223 = 0_i64;
            l.v1224 = 0_i64;
            l.v1225 = 0_i64;
            l.v1226 = 0_i64;
            l.v1227 = 0_i64;
            l.v1228 = 0_i64;
            l.v1229 = 0_i64;
            l.v1230 = 0_i64;
            l.v1231 = 0_i64;
            l.v1232 = 0_i64;
            l.v1233 = 0_i64;
            l.v1234 = 0_i64;
            l.v1235 = 0_i64;
            l.v1236 = 0_i64;
            l.v1237 = 0_i64;
            l.v1238 = 0_i64;
            l.v1239 = 0_i64;
            l.v1240 = 1_i64;
            l.v1241 = 4607182418800017408_i64;
            l.v1242 = 0_i64;
            l.v1243 = 0_i64;
            l.v1244 = 0_i64;
            l.v1245 = 0_i64;
            l.v1246 = 0_i64;
            l.v1247 = 0_i64;
            l.v1248 = 0_i64;
            l.v1249 = 0_i64;
            l.v1250 = 0_i64;
            l.v1251 = 0_i64;
            l.v1252 = 0_i64;
            l.v1253 = 0_i64;
            l.v1254 = 0_i64;
            l.v1255 = 0_i64;
            l.v1256 = 0_i64;
            l.v1257 = 0_i64;
            l.v1258 = 0_i64;
            l.v1259 = 0_i64;
            l.v1260 = 0_i64;
            l.v1261 = 0_i64;
            l.v1262 = 0_i64;
            l.v1263 = 0_i64;
            l.v1264 = 0_i64;
            l.v1265 = 0_i64;
            l.v1266 = 0_i64;
            l.v1267 = 0_i64;
            l.v1268 = 0_i64;
            l.v1269 = 0_i64;
            l.v1270 = 0_i64;
            l.v1271 = 0_i64;
            l.v1272 = 0_i64;
            l.v1273 = 0_i64;
            l.v1274 = 0_i64;
            l.v1275 = 0_i64;
            l.v1276 = 0_i64;
            l.v1277 = 0_i64;
            l.v1278 = 0_i64;
            l.v1279 = 0_i64;
            l.v1280 = 0_i64;
            l.v1281 = 0_i64;
            l.v1282 = 0_i64;
            l.v1283 = 0_i64;
            l.v1284 = 0_i64;
            l.v1285 = 0_i64;
            l.v1286 = 0_i64;
            l.v1287 = 0_i64;
            l.v1288 = 0_i64;
            l.v1289 = 0_i64;
            l.v1290 = 0_i64;
            l.v1291 = 0_i64;
            l.v1292 = 0_i64;
            l.v1293 = 0_i64;
            l.v1294 = 0_i64;
            l.v1295 = 0_i64;
            l.v1296 = 0_i64;
            l.v1297 = 0_i64;
            l.v1298 = 0_i64;
            l.v1299 = 0_i64;
            l.v1300 = 0_i64;
            l.v1301 = 0_i64;
            l.v1302 = 0_i64;
            l.v1303 = 0_i64;
            l.v1304 = 0_i64;
            l.v1305 = 1_i64;
            l.v1306 = 4607182418800017408_i64;
            l.v1307 = 0_i64;
            l.v1308 = 0_i64;
            l.v1309 = 0_i64;
            l.v1310 = 0_i64;
            l.v1311 = 0_i64;
            l.v1312 = 0_i64;
            l.v1313 = 0_i64;
            l.v1314 = 0_i64;
            l.v1315 = 0_i64;
            l.v1316 = 0_i64;
            l.v1317 = 0_i64;
            l.v1318 = 0_i64;
            l.v1319 = 0_i64;
            l.v1320 = 0_i64;
            l.v1321 = 0_i64;
            l.v1322 = 0_i64;
            l.v1323 = 0_i64;
            l.v1324 = 0_i64;
            l.v1325 = 0_i64;
            l.v1326 = 0_i64;
            l.v1327 = 0_i64;
            l.v1328 = 0_i64;
            l.v1329 = 0_i64;
            l.v1330 = 0_i64;
            l.v1331 = 0_i64;
            l.v1332 = 0_i64;
            l.v1333 = 0_i64;
            l.v1334 = 0_i64;
            l.v1335 = 0_i64;
            l.v1336 = 0_i64;
            l.v1337 = 0_i64;
            l.v1338 = 0_i64;
            l.v1339 = 0_i64;
            l.v1340 = 0_i64;
            l.v1341 = 0_i64;
            l.v1342 = 0_i64;
            l.v1343 = 0_i64;
            l.v1344 = 0_i64;
            l.v1345 = 0_i64;
            l.v1346 = 0_i64;
            l.v1347 = 0_i64;
            l.v1348 = 0_i64;
            l.v1349 = 0_i64;
            l.v1350 = 0_i64;
            l.v1351 = 0_i64;
            l.v1352 = 0_i64;
            l.v1353 = 0_i64;
            l.v1354 = 0_i64;
            l.v1355 = 0_i64;
            l.v1356 = 0_i64;
            l.v1357 = 0_i64;
            l.v1358 = 0_i64;
            l.v1359 = 0_i64;
            l.v1360 = 0_i64;
            l.v1361 = 0_i64;
            l.v1362 = 0_i64;
            l.v1363 = 0_i64;
            l.v1364 = 0_i64;
            l.v1365 = 0_i64;
            l.v1366 = 0_i64;
            l.v1367 = 0_i64;
            l.v1368 = 0_i64;
            l.v1369 = 0_i64;
            l.v1370 = 1_i64;
            l.v1371 = 4607182418800017408_i64;
            l.v1372 = 0_i64;
            l.v1373 = 0_i64;
            l.v1374 = 0_i64;
            l.v1375 = 0_i64;
            l.v1376 = 0_i64;
            l.v1377 = 0_i64;
            l.v1378 = 0_i64;
            l.v1379 = 0_i64;
            l.v1380 = 0_i64;
            l.v1381 = 0_i64;
            l.v1382 = 0_i64;
            l.v1383 = 0_i64;
            l.v1384 = 0_i64;
            l.v1385 = 0_i64;
            l.v1386 = 0_i64;
            l.v1387 = 0_i64;
            l.v1388 = 0_i64;
            l.v1389 = 0_i64;
            l.v1390 = 0_i64;
            l.v1391 = 0_i64;
            l.v1392 = 0_i64;
            l.v1393 = 0_i64;
            l.v1394 = 0_i64;
            l.v1395 = 0_i64;
            l.v1396 = 0_i64;
            l.v1397 = 0_i64;
            l.v1398 = 0_i64;
            l.v1399 = 0_i64;
            l.v1400 = 0_i64;
            l.v1401 = 0_i64;
            l.v1402 = 0_i64;
            l.v1403 = 0_i64;
            l.v1404 = 0_i64;
            l.v1405 = 0_i64;
            l.v1406 = 0_i64;
            l.v1407 = 0_i64;
            l.v1408 = 0_i64;
            l.v1409 = 0_i64;
            l.v1410 = 0_i64;
            l.v1411 = 0_i64;
            l.v1412 = 0_i64;
            l.v1413 = 0_i64;
            l.v1414 = 0_i64;
            l.v1415 = 0_i64;
            l.v1416 = 0_i64;
            l.v1417 = 0_i64;
            l.v1418 = 0_i64;
            l.v1419 = 0_i64;
            l.v1420 = 0_i64;
            l.v1421 = 0_i64;
            l.v1422 = 0_i64;
            l.v1423 = 0_i64;
            l.v1424 = 0_i64;
            l.v1425 = 0_i64;
            l.v1426 = 0_i64;
            l.v1427 = 0_i64;
            l.v1428 = 0_i64;
            l.v1429 = 0_i64;
            l.v1430 = 0_i64;
            l.v1431 = 0_i64;
            l.v1432 = 0_i64;
            l.v1433 = 0_i64;
            l.v1434 = 0_i64;
            l.v1435 = (0_i64 as i8);
            let _ = qmemcpy(&[l.v1437, l.v1099, 0_i64]);
            l.v1436 = ((l.v1098 as i64) as i128);
            l.v1438 = (0_i64 as i128);
            l.v1439 = (0_i64 as i128);
            l.v1440 = 4607182418800017408_i64;
            l.v1441 = (256_i64 as i16);
            l.v1442 = (0_i64 as i8);
            l.v1443 = (0_i64 as i128);
            l.v1444 = (0_i64 as i128);
            l.v1445 = (0_i64 as i128);
            l.v1446 = (0_i64 as i128);
            l.v1447 = (256_i64 as i16);
            l.v1448 = (0_i64 as i8);
            l.v1449 = (0_i64 as i8);
            let _ = qmemcpy(&[l.v1450, l.v977, 0_i64]);
            l.v1451 = 4647503709213818880_i64;
            l.v1452 = 72339073309605888_i64;
            l.v1453 = (0_i64 as i16);
            let _ = ((l.v1492.wrapping_add(26_i64)), 2_i64);
            let _ = ((l.v1492.wrapping_add(34_i64)), 2_i64);
            let _ = ((l.v1492.wrapping_add(42_i64)), 2_i64);
            let _ = ((l.v1492.wrapping_add(50_i64)), 2_i64);
            let _ = ((l.v1492.wrapping_add(58_i64)), 2_i64);
            let _ = ((l.v1492.wrapping_add(66_i64)), 2_i64);
            let _ = ((l.v1492.wrapping_add(74_i64)), 2_i64);
            let _ = ((l.v1492.wrapping_add(82_i64)), 2_i64);
            let _ = ((l.v1492.wrapping_add(90_i64)), 2_i64);
            let _ = ((l.v1492.wrapping_add(98_i64)), 2_i64);
            let _ = ((l.v1492.wrapping_add(106_i64)), 2_i64);
            let _ = ((l.v1492.wrapping_add(114_i64)), 2_i64);
            let _ = ((l.v1492.wrapping_add(122_i64)), 2_i64);
            let _ = ((l.v1492.wrapping_add(130_i64)), 2_i64);
            let _ = ((l.v1492.wrapping_add(138_i64)), 2_i64);
            let _ = ((l.v1492.wrapping_add(146_i64)), 2_i64);
            let _ = ((l.v1492.wrapping_add(154_i64)), 2_i64);
            let _ = ((l.v1492.wrapping_add(166_i64)), 2_i64);
            let _ = ((l.v1492.wrapping_add(178_i64)), 2_i64);
            l.v1493 = (1050253722_i64 as i32);
            l.v1494 = (2_i64 as i32);
            l.v1458 = (l.v666 as i64);
            l.v1459 = 0_i64;
            l.v1460 = 0_i64;
            l.v1461 = 8_i64;
            let _ = qmemcpy(&[l.v1462, l.v727, 0_i64]);
            l.v1463 = (0_i64 as i128);
            l.v1464 = ((0_i64.wrapping_add(4_i64)) as i32);
            l.v1465 = ((l.v673 as i64) as f64);
            l.v1466 = l.v661;
            l.v1467 = ((l.v663 as i64).wrapping_add(0_i64));
            let _ = memcpy(&[l.v1468, (l.v1104 as i64), 384_i64]);
            let _ = ((l.v1468.wrapping_add(48_i64)), l.v667);
            let _ = ((l.v1468.wrapping_add(49_i64)), (l.v679 as i64));
            let _ = ((l.v1468.wrapping_add(51_i64)), (l.v745 as i64));
            let _ = ((((l.v1468.wrapping_add(52_i64)) as u32) as i64), DWORD2(&[(l.v745 as i64)]));
            let _ = ((((((l.v1468.wrapping_add(52_i64)) as u64) >> 32) as u8) as i64), (l.v662 as i64));
            let _ = qmemcpy(&[((l.v1468.wrapping_add(52_i64)).wrapping_add(5_i64)), l.v887, 40_i64]);
            let _ = qmemcpy(&[((l.v1468.wrapping_add(57_i64)).wrapping_add(5_i64)), l.v1097, 40_i64]);
            let _ = qmemcpy(&[((l.v1468.wrapping_add(62_i64)).wrapping_add(5_i64)), l.v869, 40_i64]);
            let _ = ((((l.v1468.wrapping_add(70_i64)) as u8) as i64), -1_i64);
            let _ = ((((l.v1468.wrapping_add(72_i64)) as u8) as i64), -1_i64);
            let _ = ((((l.v1468.wrapping_add(74_i64)) as u8) as i64), -1_i64);
            let _ = ((((l.v1468.wrapping_add(76_i64)) as u8) as i64), -1_i64);
            let _ = ((((l.v1468.wrapping_add(78_i64)) as u8) as i64), -1_i64);
            let _ = ((((l.v1468.wrapping_add(80_i64)) as u8) as i64), -1_i64);
            let _ = ((((l.v1468.wrapping_add(82_i64)) as u8) as i64), -1_i64);
            let _ = ((((l.v1468.wrapping_add(84_i64)) as u8) as i64), -1_i64);
            let _ = ((((l.v1468.wrapping_add(86_i64)) as u8) as i64), -1_i64);
            let _ = ((((l.v1468.wrapping_add(88_i64)) as u8) as i64), -1_i64);
            let _ = ((((l.v1468.wrapping_add(90_i64)) as u8) as i64), -1_i64);
            let _ = ((((l.v1468.wrapping_add(92_i64)) as u8) as i64), -1_i64);
            let _ = ((((l.v1468.wrapping_add(94_i64)) as u8) as i64), -1_i64);
            let _ = ((((l.v1468.wrapping_add(96_i64)) as u8) as i64), -1_i64);
            let _ = ((((l.v1468.wrapping_add(98_i64)) as u8) as i64), -1_i64);
            let _ = ((((l.v1468.wrapping_add(100_i64)) as u8) as i64), -1_i64);
            let _ = ((((l.v1468.wrapping_add(102_i64)) as u8) as i64), -1_i64);
            let _ = (((l.v1468.wrapping_add(105_i64)).wrapping_add(7_i64)), ((l.v1102.wrapping_add(3_i64)).wrapping_add(6_i64)));
            let _ = (((l.v1468.wrapping_add(104_i64)).wrapping_add(1_i64)), (l.v1102.wrapping_add(2_i64)));
            let _ = (((l.v1468.wrapping_add(102_i64)).wrapping_add(1_i64)), l.v1102);
            l.v1498 = (l.v3 as i8);
            let _ = ((l.v1469.wrapping_add(93_i64)), 4607182418800017408_i64);
            let _ = ((((l.v1469.wrapping_add(94_i64)) as u32) as i64), -1_i64);
            let _ = (((l.v1469.wrapping_add(94_i64)).wrapping_add(4_i64)), 0_i64);
            let _ = (((l.v1469.wrapping_add(95_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.v1469.wrapping_add(96_i64)).wrapping_add(1_i64)), 1_i64);
            l.v1482 = 0_i64;
            l.v1499 = (256_i64 as i16);
            l.v1500 = (0_i64 as i8);
            l.v1501 = ((l.v3 ^ 1_i64) as i8);
            let _ = memset(&[l.v1502, 0_i64, 7_i64]);
            let _ = ((l.v1502.wrapping_add(7_i64)), 1_i64);
            l.v1503 = (0_i64 as i32);
            l.v1483 = (0_i64 as i128);
            l.v1484 = (0_i64 as i128);
            let _ = ((((l.v1469.wrapping_add(92_i64)) as u32) as i64), 0_i64);
            l.v1485 = (0_i64 as i128);
            let _ = memset(&[l.v1486, 0_i64, 0_i64]);
            let _ = ((l.v1469.wrapping_add(97_i64)), (l.v978 as i64));
            let _ = qmemcpy(&[(l.v1469.wrapping_add(99_i64)), l.v979, 32_i64]);
            let _ = memset(&[(l.v1469.wrapping_add(103_i64)), 0_i64, 57_i64]);
            l.v1487 = ((l.v734 as i64) as i128);
            l.v1454 = 0_i64;
            l.v1455 = 0_i64;
            let _ = memset(&[l.v1488, 0_i64, 0_i64]);
            l.v1490 = (l.v845 as i64);
            l.v1489 = ((l.v844 as i64) as i128);
            l.v1495 = (0_i64 as i32);
            let _ = ((l.v1469.wrapping_add(85_i64)), 4_i64);
            let _ = ((l.v1469.wrapping_add(86_i64)), l.v323);
            l.v1504 = 0_i64;
            let _ = ((l.v1469.wrapping_add(87_i64)), 0_i64);
            l.v1491 = 4607182418800017408_i64;
            l.v1496 = (0_i64 as i32);
            l.v1456 = 0_i64;
            let _ = memset(&[l.v1492, 0_i64, 17_i64]);
            let _ = ((((l.v1469.wrapping_add(111_i64)) as u8) as i64), 2_i64);
            l.v1457 = 0_i64;
            let _ = ((l.v1468.wrapping_add(108_i64)), 2_i64);
            let _ = ((l.v1468.wrapping_add(110_i64)), 0_i64);
            let _ = ((((l.v1468.wrapping_add(111_i64)) as u32) as i64), 0_i64);
            let _ = ((((l.v1468.wrapping_add(112_i64)) as u8) as i64), 0_i64);
            let _ = ((((((l.v1468.wrapping_add(112_i64)) as u64) >> 32) as u16) as i64), 0_i64);
            l.v1505 = (256_i64 as i32);
            let _ = ((l.v1469.wrapping_add(89_i64)), 64_i64);
            let _ = ((l.v1469.wrapping_add(90_i64)), l.v325);
            let _ = ((l.v1469.wrapping_add(91_i64)), 0_i64);
            let _ = (0_i64, 0_i64);
            l.v667 = -9223372036854775807_i64;
            l.v20 = 0_i64;
            return Some(1371);
        }
        1371 => {
            l.v326 = (0_i64.wrapping_add((0_i64.wrapping_add(80_i64))));
            l.v327 = ((if (l.v326 == -12_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v3 = (l.v326.wrapping_add(12_i64));
            return Some(if (l.v3 < 0_i64) { 1372 } else { 1374 });
        }
        1372 => {
            return Some(999);
        }
        1373 => {
            return Some(1374);
        }
        1374 => {
            let _ = (((l.v663 as i64).wrapping_add(0_i64)), (0_i64.wrapping_add((0_i64.wrapping_add(80_i64)))));
            return Some(if ((l.v327 as i64) != 0_i64) { 1375 } else { 1376 });
        }
        1375 => {
            let _ = ((l.v973 as i64), 0_i64);
            let _ = (((l.v973 as i64).wrapping_add(1_i64)), 1_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            return Some(1383);
        }
        1376 => {
            l.v328 = malloc(&[l.v3]);
            return Some(if (l.v328 == 0_i64) { 1377 } else { 1379 });
        }
        1377 => {
            return Some(1367);
        }
        1378 => {
            return Some(1379);
        }
        1379 => {
            l.v329 = l.v328;
            let _ = ((l.v973 as i64), l.v3);
            let _ = (((l.v973 as i64).wrapping_add(1_i64)), l.v328);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            l.v330 = (((l.v663 as i64).wrapping_add(0_i64)) as u64);
            return Some(if (((l.v663 as i64).wrapping_add(0_i64)) < -12_i64) { 1380 } else { 1382 });
        }
        1380 => {
            l.v331 = 0_i64;
            return Some(1384);
        }
        1381 => {
            return Some(1382);
        }
        1382 => {
            return Some(1383);
        }
        1383 => {
            let _ = sub_1a6b20(&[(l.v973 as i64), 0_i64, 12_i64, 1_i64, 1_i64]);
            l.v330 = (((l.v663 as i64).wrapping_add(0_i64)) as u64);
            l.v331 = (0_i64.wrapping_add(0_i64));
            l.v329 = ((l.v973 as i64).wrapping_add(1_i64));
            l.v3 = (l.v973 as i64);
            return Some(1384);
        }
        1384 => {
            let _ = qmemcpy(&[(l.v329.wrapping_add(l.v331)), ("kro_setngss_".as_ptr() as i64), 12_i64]);
            l.v332 = (l.v331.wrapping_add(12_i64));
            let _ = ((0_i64.wrapping_add(0_i64)), l.v332);
            l.v661 = (0_i64.wrapping_add((0_i64.wrapping_add(72_i64))));
            return Some(if ((l.v330 as i64) > (l.v3.wrapping_sub(l.v332))) { 1385 } else { 1386 });
        }
        1385 => {
            let _ = sub_1a6b20(&[(l.v973 as i64), l.v332, (l.v330 as i64), 1_i64, 1_i64]);
            l.v330 = (((l.v663 as i64).wrapping_add(0_i64)) as u64);
            l.v329 = ((l.v973 as i64).wrapping_add(1_i64));
            l.v332 = (0_i64.wrapping_add(0_i64));
            return Some(1390);
        }
        1386 => {
            return Some(if ((l.v330 as i64) == 0_i64) { 1387 } else { 1389 });
        }
        1387 => {
            return Some(1391);
        }
        1388 => {
            return Some(1389);
        }
        1389 => {
            return Some(1390);
        }
        1390 => {
            let _ = memcpy(&[(l.v332.wrapping_add(l.v329)), l.v661, (l.v330 as i64)]);
            l.v330 = (((l.v663 as i64).wrapping_add(0_i64)) as u64);
            l.v329 = ((l.v973 as i64).wrapping_add(1_i64));
            return Some(1391);
        }
        1391 => {
            l.v333 = ((l.v330 as i64).wrapping_add(l.v332));
            let _ = ((0_i64.wrapping_add(0_i64)), l.v333);
            let _ = (((l.v679 as i64).wrapping_add(0_i64)), l.v329);
            let _ = sub_b70a60(&[(l.v978 as i64), l.v329, l.v333]);
            let _ = ((l.a1 as i64), ((l.v978 as i64).wrapping_add(1_i64)));
            l.v334 = (0_i64.wrapping_add(40_i64));
            let _ = (((l.a1 as i64).wrapping_add(1_i64)), (0_i64.wrapping_add(56_i64)));
            l.v335 = (0_i64.wrapping_add(49_i64));
            return Some(if ((l.v1498 as i64) != 0_i64) { 1392 } else { 1393 });
        }
        1392 => {
            l.v334 = (0_i64.wrapping_add(64_i64));
            return Some(1394);
        }
        1393 => {
            let _ = (((l.a1 as i64).wrapping_add(1_i64)), (0_i64.wrapping_add(32_i64)));
            l.v335 = (0_i64.wrapping_add(25_i64));
            return Some(1394);
        }
        1394 => {
            l.v336 = (0_i64.wrapping_add(48_i64));
            return Some(if ((l.v1498 as i64) == 0_i64) { 1395 } else { 1396 });
        }
        1395 => {
            l.v336 = (0_i64.wrapping_add(24_i64));
            return Some(1396);
        }
        1396 => {
            l.v3 = (0_i64.wrapping_add(l.v334));
            l.v337 = ((0_i64.wrapping_add(((l.a1 as i64).wrapping_add(1_i64)))) as u64);
            let _ = (((l.a1 as i64).wrapping_add(1_i64)), (0_i64.wrapping_add(l.v335)));
            l.v338 = ((0_i64.wrapping_add(l.v336)) as i32);
            l.v662 = (((l.v978 as i64).wrapping_add(1_i64)) as u64);
            let _ = ((l.v666 as i64), ((l.v978 as i64).wrapping_add(0_i64)));
            return Some(if ((((l.v978 as i64).wrapping_add(0_i64)) == -1_i64) || (((l.v978 as i64).wrapping_add(1_i64)) == 0_i64)) { 1397 } else { 1424 });
        }
        1397 => {
            return Some(if ((0_i64.wrapping_add(l.v336)) != 0_i64) { 1398 } else { 1418 });
        }
        1398 => {
            let _ = ((l.a1 as i64), -9223372036854775807_i64);
            l.v11 = ((l.v663 as i64).wrapping_add(0_i64));
            return Some(if ((l.v338 as i64) == 1_i64) { 1399 } else { 1401 });
        }
        1399 => {
            return Some(1407);
        }
        _ => None,
    }
}

// split-helper 36/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=1400..1440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part35(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1400 => {
            return Some(1401);
        }
        1401 => {
            return Some(if (l.v3 < 0_i64) { 1402 } else { 1404 });
        }
        1402 => {
            return Some(999);
        }
        1403 => {
            return Some(1404);
        }
        1404 => {
            return Some(if (l.v3 == 0_i64) { 1405 } else { 1412 });
        }
        1405 => {
            let _ = (((l.a1 as i64).wrapping_add(1_i64)), 1_i64);
            return Some(1406);
        }
        1406 => {
            l.v333 = (((l.a1 as i64).wrapping_add(1_i64)).wrapping_shr((8_i64 as u32)));
            let _ = ((l.a1 as i64), l.v3);
            return Some(1407);
        }
        1407 => {
            l.v356 = (0_i64.wrapping_add(0_i64));
            return Some(if (l.v356 == 0_i64) { 1408 } else { 1410 });
        }
        1408 => {
            return Some(1516);
        }
        1409 => {
            return Some(1410);
        }
        1410 => {
            return Some(1531);
        }
        1411 => {
            return Some(1412);
        }
        1412 => {
            l.v340 = malloc(&[l.v3]);
            return Some(1413);
        }
        1413 => {
            return Some(if (l.v340 == 0_i64) { 1414 } else { 1416 });
        }
        1414 => {
            return Some(1367);
        }
        1415 => {
            return Some(1416);
        }
        1416 => {
            l.v341 = l.v340;
            let _ = memcpy(&[l.v340, (l.v337 as i64), l.v3]);
            let _ = (((l.a1 as i64).wrapping_add(1_i64)), l.v341);
            l.v11 = ((l.v663 as i64).wrapping_add(0_i64));
            return Some(1406);
        }
        1417 => {
            return Some(1418);
        }
        1418 => {
            l.v333 = ((l.v337 as i64).wrapping_shr((8_i64 as u32)));
            let _ = (((l.a1 as i64).wrapping_add(1_i64)), (l.v337 as i64));
            let _ = ((l.a1 as i64), -9223372036854775808_i64);
            return Some(1419);
        }
        1419 => {
            l.v11 = ((l.v663 as i64).wrapping_add(0_i64));
            l.v356 = (0_i64.wrapping_add(0_i64));
            return Some(if (l.v356 == 0_i64) { 1420 } else { 1422 });
        }
        1420 => {
            return Some(1516);
        }
        1421 => {
            return Some(1422);
        }
        1422 => {
            return Some(1531);
        }
        1423 => {
            return Some(1424);
        }
        1424 => {
            l.v333 = (l.v979.wrapping_add(0_i64));
            return Some(match (l.v979.wrapping_add(0_i64)) {
                4_i64 => 1426, /* unrecovered variant at 0x5c6690 */
                5_i64 => 1485, /* unrecovered variant at 0x5c6690 */
                9_i64 => 1490, /* unrecovered variant at 0x5c6690 */
                _ => 1510, /* unrecovered default arm at 0x5c6690 */
            });
        }
        1425 => {
            return Some(1426);
        }
        1426 => {
            return Some(if (((l.v978 as i64).wrapping_add(1_i64)) != 1702195828_i64) { 1427 } else { 1482 });
        }
        1427 => {
            return Some(1428);
        }
        1428 => {
            let _ = ((l.v1551 as i64), 0_i64);
            let _ = (((l.v1551 as i64).wrapping_add(1_i64)), 1_i64);
            let _ = (((l.v1552 as i64).wrapping_add(0_i64)), 0_i64);
            l.v11 = ((l.v663 as i64).wrapping_add(0_i64));
            return Some(1429);
        }
        1429 => {
            l.v343 = ((l.a1 as i64).wrapping_add(l.v333));
            l.v344 = 1_i64;
            l.v3 = 0_i64;
            l.v345 = (l.a1 as i64);
            return Some(1430);
        }
        1430 => {
            return Some(if (2_i64 != 0_i64) { 1431 } else { 1443 });
        }
        1431 => {
            l.v346 = (l.v345 as u32);
            return Some(if (((l.v346 as i64) & 128_i64) == 0_i64) { 1432 } else { 1441 });
        }
        1432 => {
            l.v345 = (l.v345 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.v346 as i64) & 4294967293_i64) != 60_i64) { 1433 } else { 1435 });
        }
        1433 => {
            return Some(1459);
        }
        1434 => {
            return Some(1435);
        }
        1435 => {
            return Some(1436);
        }
        1436 => {
            return Some(if (l.v345 == l.v343) { 1437 } else { 1439 });
        }
        1437 => {
            l.a1 = ((l.v1551 as i64) as i128);
            l.v20 = 0_i64;
            return Some(1514);
        }
        1438 => {
            return Some(1439);
        }
        1439 => {
            return Some(1430);
        }
        _ => None,
    }
}

// split-helper 37/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=1440..1480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part36(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1a6b20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1440 => {
            return Some(1441);
        }
        1441 => {
            return Some(1443);
        }
        1442 => {
            return Some(1430);
        }
        1443 => {
            l.v347 = (((l.v346 as i64) & 31_i64) as i32);
            l.v348 = (((l.v345.wrapping_add(1_i64)) & 63_i64) as i32);
            return Some(if ((l.v346 as i64) <= 223_i64) { 1444 } else { 1449 });
        }
        1444 => {
            l.v345 = (l.v345 as i64).wrapping_add(2_i64);
            l.v346 = (((l.v348 as i64) | ((l.v347 as i64).wrapping_shl((6_i64 as u32)))) as u32);
            return Some(if ((((l.v348 as i64) & 4294967293_i64) | ((l.v347 as i64).wrapping_shl((6_i64 as u32)))) != 60_i64) { 1445 } else { 1447 });
        }
        1445 => {
            return Some(1459);
        }
        1446 => {
            return Some(1447);
        }
        1447 => {
            return Some(1436);
        }
        1448 => {
            return Some(1449);
        }
        1449 => {
            l.v349 = ((((l.v348 as i64).wrapping_shl((6_i64 as u32))) | ((l.v345.wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if ((l.v346 as i64) >= 240_i64) { 1450 } else { 1455 });
        }
        1450 => {
            l.v350 = ((l.v345.wrapping_add(3_i64)) as u8);
            l.v345 = (l.v345 as i64).wrapping_add(4_i64);
            l.v346 = (((((l.v347 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v349 as i64).wrapping_shl((6_i64 as u32))) | ((l.v350 as i64) & 63_i64))) as u32);
            return Some(if (((l.v346 as i64) & 4294967293_i64) != 60_i64) { 1451 } else { 1453 });
        }
        1451 => {
            return Some(1459);
        }
        1452 => {
            return Some(1453);
        }
        1453 => {
            return Some(1436);
        }
        1454 => {
            return Some(1455);
        }
        1455 => {
            l.v345 = (l.v345 as i64).wrapping_add(3_i64);
            l.v346 = ((((l.v347 as i64).wrapping_shl((12_i64 as u32))) | (l.v349 as i64)) as u32);
            return Some(if ((((l.v347 as i64).wrapping_shl((12_i64 as u32))) | ((l.v349 as i64) & 4294967293_i64)) == 60_i64) { 1456 } else { 1458 });
        }
        1456 => {
            return Some(1436);
        }
        1457 => {
            return Some(1458);
        }
        1458 => {
            return Some(1459);
        }
        1459 => {
            l.v351 = (1_i64 as u64);
            return Some(if ((l.v346 as i64) >= 128_i64) { 1460 } else { 1463 });
        }
        1460 => {
            l.v351 = (2_i64 as u64);
            return Some(if ((l.v346 as i64) >= 2048_i64) { 1461 } else { 1462 });
        }
        1461 => {
            l.v351 = ((4_i64.wrapping_sub((if ((l.v346 as i64) < 0_i64) { 1_i64 } else { 0_i64 }))) as u64);
            return Some(1462);
        }
        1462 => {
            return Some(1463);
        }
        1463 => {
            return Some(if ((l.v351 as i64) > ((l.v1551 as i64).wrapping_sub(l.v3))) { 1464 } else { 1468 });
        }
        1464 => {
            let _ = sub_1a6b20(&[(l.v1551 as i64), l.v3, (l.v351 as i64), 1_i64, 1_i64]);
            l.v11 = ((l.v663 as i64).wrapping_add(0_i64));
            l.v344 = ((l.v1551 as i64).wrapping_add(1_i64));
            return Some(if ((l.v346 as i64) >= 128_i64) { 1465 } else { 1467 });
        }
        1465 => {
            return Some(1470);
        }
        1466 => {
            return Some(1467);
        }
        1467 => {
            return Some(1479);
        }
        1468 => {
            return Some(if ((l.v346 as i64) >= 128_i64) { 1469 } else { 1478 });
        }
        1469 => {
            return Some(1470);
        }
        1470 => {
            l.v352 = ((((l.v346 as i64) & 63_i64) | 128_i64) as i8);
            l.v353 = (((l.v346 as i64).wrapping_shr((6_i64 as u32))) as u32);
            return Some(if ((l.v346 as i64) >= 2048_i64) { 1471 } else { 1475 });
        }
        1471 => {
            l.v354 = ((((l.v353 as i64) & 63_i64) | 128_i64) as i8);
            l.v355 = (((l.v346 as i64).wrapping_shr((12_i64 as u32))) as u32);
            return Some(if ((l.v346 as i64) > 65535_i64) { 1472 } else { 1473 });
        }
        1472 => {
            let _ = ((l.v344.wrapping_add(l.v3)), (((l.v346 as i64).wrapping_shr((18_i64 as u32))) | 240_i64));
            let _ = ((l.v344.wrapping_add((l.v3.wrapping_add(1_i64)))), (((l.v355 as i64) & 63_i64) | 128_i64));
            let _ = ((l.v344.wrapping_add((l.v3.wrapping_add(2_i64)))), (l.v354 as i64));
            let _ = ((l.v344.wrapping_add((l.v3.wrapping_add(3_i64)))), (l.v352 as i64));
            return Some(1474);
        }
        1473 => {
            let _ = ((l.v344.wrapping_add(l.v3)), ((l.v355 as i64) | 224_i64));
            let _ = ((l.v344.wrapping_add((l.v3.wrapping_add(1_i64)))), (l.v354 as i64));
            let _ = ((l.v344.wrapping_add((l.v3.wrapping_add(2_i64)))), (l.v352 as i64));
            return Some(1474);
        }
        1474 => {
            return Some(1476);
        }
        1475 => {
            let _ = ((l.v344.wrapping_add(l.v3)), ((l.v353 as i64) | 192_i64));
            let _ = ((l.v344.wrapping_add((l.v3.wrapping_add(1_i64)))), (l.v352 as i64));
            return Some(1476);
        }
        1476 => {
            return Some(1480);
        }
        1477 => {
            return Some(1478);
        }
        1478 => {
            return Some(1479);
        }
        1479 => {
            let _ = ((l.v344.wrapping_add(l.v3)), (l.v346 as i64));
            return Some(1480);
        }
        _ => None,
    }
}

// split-helper 38/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=1480..1520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part37(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BYTE8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1480 => {
            l.v3 = (l.v3 as i64).wrapping_add((l.v351 as i64));
            let _ = (((l.v1552 as i64).wrapping_add(0_i64)), l.v3);
            return Some(1436);
        }
        1481 => {
            return Some(1482);
        }
        1482 => {
            let _ = (BYTE8(&[(l.a1 as i64)]), 1_i64);
            return Some(1483);
        }
        1483 => {
            let _ = ((l.a1 as i64), -9223372036854775807_i64);
            return Some(1419);
        }
        1484 => {
            return Some(1485);
        }
        1485 => {
            l.v342 = (bcmp(&[((l.v978 as i64).wrapping_add(1_i64)), 0_i64, 5_i64]) as i32);
            let _ = ((l.a1 as i64), (l.v662 as i64));
            return Some(if ((l.v342 as i64) != 0_i64) { 1486 } else { 1488 });
        }
        1486 => {
            return Some(1428);
        }
        1487 => {
            return Some(1488);
        }
        1488 => {
            let _ = (((l.a1 as i64).wrapping_add(1_i64)), 0_i64);
            return Some(1483);
        }
        1489 => {
            return Some(1490);
        }
        1490 => {
            l.v665 = ((l.a1 as i64).wrapping_add(1_i64));
            l.v339 = (bcmp(&[((l.v978 as i64).wrapping_add(1_i64)), 0_i64, 9_i64]) as i32);
            let _ = ((l.a1 as i64), (l.v662 as i64));
            return Some(if ((l.v339 as i64) != 0_i64) { 1491 } else { 1493 });
        }
        1491 => {
            return Some(1428);
        }
        1492 => {
            return Some(1493);
        }
        1493 => {
            l.v11 = ((l.v663 as i64).wrapping_add(0_i64));
            return Some(if ((l.v338 as i64) != 0_i64) { 1494 } else { 1505 });
        }
        1494 => {
            let _ = ((l.a1 as i64), -9223372036854775807_i64);
            let _ = (((l.a1 as i64).wrapping_add(1_i64)), l.v665);
            return Some(if ((l.v338 as i64) == 1_i64) { 1495 } else { 1497 });
        }
        1495 => {
            return Some(1407);
        }
        1496 => {
            return Some(1497);
        }
        1497 => {
            return Some(if (l.v3 < 0_i64) { 1498 } else { 1500 });
        }
        1498 => {
            return Some(999);
        }
        1499 => {
            return Some(1500);
        }
        1500 => {
            let _ = (((l.a1 as i64).wrapping_add(1_i64)), 1_i64);
            return Some(if (l.v3 == 0_i64) { 1501 } else { 1503 });
        }
        1501 => {
            return Some(1406);
        }
        1502 => {
            return Some(1503);
        }
        1503 => {
            l.v340 = sub_308640(&[l.v3, 1_i64]);
            return Some(1413);
        }
        1504 => {
            return Some(1505);
        }
        1505 => {
            l.v333 = ((l.v337 as i64).wrapping_shr((8_i64 as u32)));
            let _ = (((l.a1 as i64).wrapping_add(1_i64)), (l.v337 as i64));
            let _ = ((l.a1 as i64), -9223372036854775808_i64);
            l.v356 = (0_i64.wrapping_add(0_i64));
            return Some(if (l.v356 == 0_i64) { 1506 } else { 1508 });
        }
        1506 => {
            return Some(1516);
        }
        1507 => {
            return Some(1508);
        }
        1508 => {
            return Some(1530);
        }
        1509 => {
            return Some(1510);
        }
        1510 => {
            let _ = ((l.v1551 as i64), 0_i64);
            let _ = (((l.v1551 as i64).wrapping_add(1_i64)), 1_i64);
            let _ = (((l.v1552 as i64).wrapping_add(0_i64)), 0_i64);
            l.v11 = ((l.v663 as i64).wrapping_add(0_i64));
            return Some(if ((l.v979.wrapping_add(0_i64)) != 0_i64) { 1511 } else { 1513 });
        }
        1511 => {
            return Some(1429);
        }
        1512 => {
            return Some(1513);
        }
        1513 => {
            let _ = (((l.a1 as i64).wrapping_add(1_i64)), 1_i64);
            l.v3 = 0_i64;
            let _ = ((l.a1 as i64), 0_i64);
            return Some(1514);
        }
        1514 => {
            l.v333 = (((l.a1 as i64).wrapping_add(1_i64)).wrapping_shr((8_i64 as u32)));
            l.v356 = (0_i64.wrapping_add(0_i64));
            return Some(if (l.v356 == 0_i64) { 1515 } else { 1528 });
        }
        1515 => {
            return Some(1516);
        }
        1516 => {
            l.v357 = (((l.a1 as i64) ^ -9223372036854775808_i64) as u64);
            return Some(if ((l.a1 as i64) >= 0_i64) { 1517 } else { 1518 });
        }
        1517 => {
            l.v357 = (2_i64 as u64);
            return Some(1518);
        }
        1518 => {
            l.v665 = ((l.a1 as i64).wrapping_add(1_i64));
            l.v358 = (l.a1 as i64);
            return Some(if ((l.v357 as i64) != 0_i64) { 1519 } else { 1523 });
        }
        1519 => {
            return Some(if ((l.v357 as i64) == 1_i64) { 1520 } else { 1521 });
        }
        _ => None,
    }
}

// split-helper 39/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=1520..1560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part38(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BYTE8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1520 => {
            let _ = ((((((l.v1551 as i64) as u64) >> 8) as u8) as i64), BYTE8(&[(l.a1 as i64)]));
            l.v359 = (1_i64 as i8);
            return Some(1522);
        }
        1521 => {
            let _ = (((l.v1551 as i64).wrapping_add(1_i64)), ((l.v333.wrapping_shl((8_i64 as u32))) | BYTE8(&[(l.a1 as i64)])));
            let _ = (((l.v1552 as i64).wrapping_add(0_i64)), l.v3);
            l.v359 = (2_i64 as i8);
            return Some(1522);
        }
        1522 => {
            return Some(1524);
        }
        1523 => {
            let _ = (((l.v1551 as i64).wrapping_add(1_i64)), ((l.v333.wrapping_shl((8_i64 as u32))) | BYTE8(&[(l.a1 as i64)])));
            l.v359 = (0_i64 as i8);
            return Some(1524);
        }
        1524 => {
            l.v670 = ((0_i64.wrapping_add((0_i64.wrapping_add(8_i64)))) as i128);
            l.v673 = ((0_i64.wrapping_add((0_i64.wrapping_add(16_i64)))) as f64);
            l.v1551 = ((((((l.v1551 as i64) >> 8) << 8) | (((l.v359 as i64) as u8) as i64))) as i128);
            let _ = ({ let _ = (l.v1551 as i64); ({ let _ = ((l.a1 as i64).wrapping_add(1_i64)); l.v11 }) });
            return Some(if ((l.v358 >= -9223372036854775806_i64) && (l.v358 != 0_i64)) { 1525 } else { 1526 });
        }
        1525 => {
            l.v671 = ((l.v360 as i64) as i128);
            let _ = free(&[((l.v333.wrapping_shl((8_i64 as u32))) | l.v665)]);
            let _ = ((l.v360 as i64), (l.v671 as i64));
            return Some(1526);
        }
        1526 => {
            l.v361 = ((_mm_cmpunord_sd(&[(l.v670 as i64), (l.v670 as i64)]).wrapping_add(0_i64)) as f64);
            let _ = ((l.v362 as i64), (((!(l.v361 as i64)) & fmax(&[(l.v360 as i64), ((l.v670 as i64).wrapping_add(0_i64))])) | ((l.v361 as i64) & (l.v360 as i64))));
            l.v363 = ((_mm_cmpunord_sd(&[(l.v673 as i64), (l.v673 as i64)]).wrapping_add(0_i64)) as f64);
            l.v364 = ((((!(l.v363 as i64)) & fmin(&[(l.v362 as i64), (l.v673 as i64)])) | ((l.v363 as i64) & (l.v362 as i64))) as u64);
            l.v333 = ((l.v364 as i64).wrapping_shr((8_i64 as u32)));
            l.v365 = (-9223372036854775808_i64 as u64);
            l.v11 = ((l.v663 as i64).wrapping_add(0_i64));
            return Some(1542);
        }
        1527 => {
            return Some(1528);
        }
        1528 => {
            return Some(1530);
        }
        1529 => {
            return Some(1530);
        }
        1530 => {
            return Some(1531);
        }
        1531 => {
            return Some(if (l.v356 == 1_i64) { 1532 } else { 1544 });
        }
        1532 => {
            l.v366 = (((l.a1 as i64) ^ -9223372036854775808_i64) as u64);
            return Some(if ((l.a1 as i64) >= 0_i64) { 1533 } else { 1534 });
        }
        1533 => {
            l.v366 = (2_i64 as u64);
            return Some(1534);
        }
        1534 => {
            return Some(if ((l.v366 as i64) == 2_i64) { 1535 } else { 1536 });
        }
        1535 => {
            l.v364 = ((((((l.v364 as i64) >> 8) << 8) | (((if (l.v3 != 0_i64) { 1_i64 } else { 0_i64 }) as u8) as i64))) as u64);
            return Some(1539);
        }
        1536 => {
            l.v364 = ((((((l.v364 as i64) >> 8) << 8) | ((BYTE8(&[(l.a1 as i64)]) as u8) as i64))) as u64);
            return Some(if ((l.v366 as i64) != 1_i64) { 1537 } else { 1538 });
        }
        1537 => {
            l.v364 = ((((((l.v364 as i64) >> 8) << 8) | (((if (((l.v333.wrapping_shl((8_i64 as u32))) | BYTE8(&[(l.a1 as i64)])) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as u8) as i64))) as u64);
            return Some(1538);
        }
        1538 => {
            return Some(1539);
        }
        1539 => {
            l.v365 = (-9223372036854775807_i64 as u64);
            return Some(if (((l.a1 as i64) >= -9223372036854775806_i64) && ((l.a1 as i64) != 0_i64)) { 1540 } else { 1541 });
        }
        1540 => {
            let _ = free(&[((l.v333.wrapping_shl((8_i64 as u32))) | BYTE8(&[(l.a1 as i64)]))]);
            l.v11 = ((l.v663 as i64).wrapping_add(0_i64));
            return Some(1541);
        }
        1541 => {
            return Some(1542);
        }
        1542 => {
            l.v367 = ((l.v333.wrapping_shl((8_i64 as u32))) | (l.v364 as i64));
            l.v369 = (((l.v365 as i64) ^ -9223372036854775808_i64) as u64);
            let _ = ((l.v671 as i64), (l.v365 as i64));
            let _ = (BYTE8(&[(l.a1 as i64)]), (l.v364 as i64));
            l.v20 = 0_i64;
            return Some(1549);
        }
        1543 => {
            return Some(1544);
        }
        1544 => {
            l.v367 = ((l.v333.wrapping_shl((8_i64 as u32))) | BYTE8(&[(l.a1 as i64)]));
            let _ = ((l.v671 as i64), (l.a1 as i64));
            return Some(if ((l.a1 as i64) >= 0_i64) { 1545 } else { 1548 });
        }
        1545 => {
            l.v368 = (l.v666 as i64);
            return Some(1546);
        }
        1546 => {
            let _ = (((l.v1551 as i64).wrapping_add(1_i64)), l.v367);
            let _ = (((l.v1552 as i64).wrapping_add(0_i64)), l.v3);
            l.v370 = (2_i64 as i8);
            return Some(1556);
        }
        1547 => {
            return Some(1548);
        }
        1548 => {
            l.v369 = (((l.a1 as i64) ^ -9223372036854775808_i64) as u64);
            return Some(1549);
        }
        1549 => {
            l.v368 = (l.v666 as i64);
            return Some(if ((l.v369 as i64) != 0_i64) { 1550 } else { 1555 });
        }
        1550 => {
            return Some(if ((l.v369 as i64) == 1_i64) { 1551 } else { 1553 });
        }
        1551 => {
            let _ = ((((((l.v1551 as i64) as u64) >> 8) as u8) as i64), BYTE8(&[(l.a1 as i64)]));
            l.v370 = (1_i64 as i8);
            return Some(1556);
        }
        1552 => {
            return Some(1553);
        }
        1553 => {
            return Some(1546);
        }
        1554 => {
            return Some(1555);
        }
        1555 => {
            let _ = (((l.v1551 as i64).wrapping_add(1_i64)), l.v367);
            l.v370 = (0_i64 as i8);
            return Some(1556);
        }
        1556 => {
            l.v1551 = ((((((l.v1551 as i64) >> 8) << 8) | (((l.v370 as i64) as u8) as i64))) as i128);
            let _ = ({ let _ = 0_i64; ({ let _ = l.v661; ({ let _ = l.v11; (l.v1551 as i64) }) }) });
            return Some(if ((l.v671 as i64) > 0_i64) { 1557 } else { 1558 });
        }
        1557 => {
            let _ = free(&[l.v367]);
            return Some(1558);
        }
        1558 => {
            return Some(if (l.v368 > 0_i64) { 1559 } else { 1560 });
        }
        1559 => {
            let _ = free(&[(l.v662 as i64)]);
            return Some(1560);
        }
        _ => None,
    }
}

// split-helper 40/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=1560..1600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part39(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BYTE8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224bc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_af8940 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1560 => {
            let _ = (0_i64, (l.v978 as i64));
            return Some(if ((l.v973 as i64) != 0_i64) { 1561 } else { 1562 });
        }
        1561 => {
            let _ = free(&[((l.v679 as i64).wrapping_add(0_i64))]);
            return Some(1562);
        }
        1562 => {
            let _ = (0_i64, 88_i64);
            return Some(if (0_i64 != 2992_i64) { 1371 } else { 1563 });
        }
        1563 => {
            let _ = memcpy(&[(l.v1551 as i64), 0_i64, 8832_i64]);
            let _ = (BYTE8(&[(l.v1557 as i64)]), 0_i64);
            l.v1559 = (0_i64 as i8);
            let _ = ((((((l.v1558 as i64) as u64) >> 8) as u8) as i64), 0_i64);
            l.v1561 = (257_i64 as i16);
            return Some(if ((l.v1562 as i64) == 1_i64) { 1564 } else { 1565 });
        }
        1564 => {
            l.v371 = (sub_af8940(&[l.v1556]) as i8);
            return Some(1566);
        }
        1565 => {
            l.v371 = (0_i64 as i8);
            return Some(1566);
        }
        1566 => {
            l.v372 = l.v664;
            l.v1560 = ((l.v371 as i64) as i8);
            return Some(if ((l.v1554 as i64) != 2_i64) { 1567 } else { 1568 });
        }
        1567 => {
            l.v1555 = (1_i64 as i8);
            return Some(1568);
        }
        1568 => {
            let _ = ((0_i64.wrapping_add(0_i64)), -1_i64);
            let _ = ({ let _ = l.v1097; 0_i64 });
            l.v373 = (0_i64 as i32);
            return Some(if ((0_i64 <= 1073741821_i64) && ((l.v373 as i64) == _InterlockedCompareExchange(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64]))) { 1569 } else { 1576 });
        }
        1569 => {
            return Some(if (0_i64 != 0_i64) { 1570 } else { 1575 });
        }
        1570 => {
            return Some(1571);
        }
        1571 => {
            return Some(if (__OFSUB__(&[((_InterlockedDecrement(&[0_i64]) & 3221225471_i64).wrapping_neg()), 1_i64]) != 0_i64) { 1572 } else { 1573 });
        }
        1572 => {
            let _ = sub_224bc0(&[0_i64]);
            return Some(1573);
        }
        1573 => {
            return Some(1640);
        }
        1574 => {
            return Some(1575);
        }
        1575 => {
            return Some(1580);
        }
        1576 => {
            // ((void (__fastcall *)(int *))sub_220380)(&dword_3283D40);
            return Some(if (0_i64 != 0_i64) { 1577 } else { 1579 });
        }
        1577 => {
            return Some(1571);
        }
        1578 => {
            return Some(1579);
        }
        1579 => {
            return Some(1580);
        }
        1580 => {
            return Some(if (0_i64 == -1_i64) { 1581 } else { 1582 });
        }
        1581 => {
            l.v21 = (-1_i64 as u64);
            return Some(1629);
        }
        1582 => {
            l.v19 = (0_i64 as u64);
            l.v21 = (0_i64 as u64);
            return Some(if (0_i64 != 0_i64) { 1583 } else { 1628 });
        }
        1583 => {
            l.v3 = 0_i64;
            l.v382 = malloc(&[0_i64]);
            return Some(if (l.v382 != 0_i64) { 1584 } else { 1586 });
        }
        1584 => {
            l.v20 = l.v382;
            let _ = memcpy(&[l.v382, l.v3, (l.v21 as i64)]);
            l.v372 = l.v664;
            return Some(1630);
        }
        1585 => {
            return Some(1586);
        }
        1586 => {
            return Some(1587);
        }
        1587 => {
            let _ = sub_16c973(&[1_i64, (l.v21 as i64)]);
            return Some(1588);
        }
        1588 => {
            let _ = sub_16c973(&[1_i64, l.v20]);
            return Some(1589);
        }
        1589 => {
            l.v655 = 0_i64;
            l.v656 = l.v3;
            l.v657 = l.v20;
            l.v658 = ((l.v21 as i64) as u64);
            l.v659 = ((l.v548 as i64) as u64);
            let _ = sub_182f040(&[(l.v548 as i64), 0_i64]);
            l.v548 = ((l.v659 as i64) as u64);
            let _ = __writefsbyte(&[4294962520_i64, 0_i64]);
            l.v21 = ((l.v658 as i64) as u64);
            l.v20 = l.v657;
            l.v3 = l.v656;
            let _ = (0_i64, l.v655);
            return Some(if (__readfsqword(&[4294962232_i64]) != 0_i64) { 1590 } else { 1592 });
        }
        1590 => {
            return Some(1591);
        }
        1591 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(1592);
        }
        1592 => {
            return Some(1593);
        }
        1593 => {
            l.v550 = (__readfsqword(&[4294962240_i64]) as u64);
            let _ = __writefsqword(&[4294962240_i64, 2_i64]);
            return Some(if ((l.v550 as i64) != 2_i64) { 1594 } else { 1599 });
        }
        1594 => {
            l.v715 = ((l.v550 as i64) as u64);
            return Some(if ((l.v550 as i64) != -1_i64) { 1595 } else { 1597 });
        }
        1595 => {
            let _ = memcpy(&[l.v1101, ((l.v548 as i64).wrapping_add(16_i64)), 0_i64]);
            return Some(1601);
        }
        1596 => {
            return Some(1597);
        }
        1597 => {
            return Some(1598);
        }
        1598 => {
            let _ = sub_225610(&[0_i64]);
            return Some(1599);
        }
        1599 => {
            l.v551 = malloc(&[28_i64]);
            return Some(if (l.v551 != 0_i64) { 1600 } else { 1623 });
        }
        _ => None,
    }
}

// split-helper 41/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=1600..1640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part40(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BYTE8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let DWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let WORD4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadh_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1846ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224bc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5d8d40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4a1c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1600 => {
            let _ = ((l.v551.wrapping_add(12_i64)), (0_i64.wrapping_add(12_i64)));
            let _ = (l.v551, 0_i64);
            let _ = ((((l.v1101.wrapping_add(33_i64)) as u8) as i64), 0_i64);
            l.v1100 = (0_i64 as u64);
            let _ = ((((l.v1101.wrapping_add(28_i64)) as u8) as i64), -1_i64);
            let _ = ((l.v1101.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v1101.wrapping_add(9_i64)), 1_i64);
            let _ = ((l.v1101.wrapping_add(10_i64)), 0_i64);
            let _ = ((l.v1101.wrapping_add(11_i64)), -1_i64);
            let _ = ((((l.v1101.wrapping_add(21_i64)) as u8) as i64), 0_i64);
            let _ = ((l.v1101.wrapping_add(25_i64)), -1_i64);
            let _ = ((l.v1101.wrapping_add(22_i64)), 7_i64);
            let _ = ((l.v1101.wrapping_add(23_i64)), l.v551);
            let _ = ((l.v1101.wrapping_add(24_i64)), 7_i64);
            let _ = ((l.v1101.wrapping_add(3_i64)), -1_i64);
            let _ = ((l.v1101.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v1101.wrapping_add(32_i64)), 0_i64);
            let _ = (((l.v1101.wrapping_add(33_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = sub_b4a1c0(&[(l.v1100 as i64), ((0.0_f64).to_bits() as i64)]);
            l.v715 = ((l.v1100 as i64) as u64);
            return Some(1601);
        }
        1601 => {
            l.v552 = malloc(&[28_i64]);
            return Some(if (l.v552 != 0_i64) { 1602 } else { 1622 });
        }
        1602 => {
            let _ = ((l.v552.wrapping_add(12_i64)), (0_i64.wrapping_add(12_i64)));
            let _ = (l.v552, 0_i64);
            let _ = ((((((l.v1103.wrapping_add(34_i64)) as u64) >> 16) as u8) as i64), 0_i64);
            let _ = ((((l.v1103.wrapping_add(34_i64)) as u16) as i64), 0_i64);
            let _ = ((l.v1103.wrapping_add(0_i64)), 0_i64);
            let _ = ((((l.v1103.wrapping_add(29_i64)) as u8) as i64), -1_i64);
            let _ = ((l.v1103.wrapping_add(9_i64)), 0_i64);
            let _ = ((l.v1103.wrapping_add(10_i64)), 1_i64);
            let _ = ((l.v1103.wrapping_add(11_i64)), 0_i64);
            let _ = ((l.v1103.wrapping_add(12_i64)), -1_i64);
            let _ = ((((l.v1103.wrapping_add(22_i64)) as u8) as i64), 0_i64);
            let _ = ((l.v1103.wrapping_add(26_i64)), -1_i64);
            let _ = ((l.v1103.wrapping_add(23_i64)), 7_i64);
            let _ = ((l.v1103.wrapping_add(24_i64)), l.v552);
            let _ = ((l.v1103.wrapping_add(25_i64)), 7_i64);
            let _ = ((l.v1103.wrapping_add(4_i64)), -1_i64);
            let _ = ((l.v1103.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v1103.wrapping_add(33_i64)), 0_i64);
            let _ = sub_b4a1c0(&[l.v1103, ((0.0_f64).to_bits() as i64)]);
            l.v553 = malloc(&[72_i64]);
            return Some(if (l.v553 != 0_i64) { 1603 } else { 1620 });
        }
        1603 => {
            l.v817 = l.v20;
            l.v818 = ((l.v21 as i64) as u64);
            let _ = (l.v553, 1_i64);
            let _ = ((l.v553.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v553.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v553.wrapping_add(6_i64)), -1_i64);
            let _ = (((l.v663 as i64).wrapping_add(0_i64)), l.v553);
            l.v816 = l.v3;
            l.v661 = 0_i64;
            return Some(if (__readfsbyte(&[4294967288_i64]) == 1_i64) { 1604 } else { 1605 });
        }
        1604 => {
            l.v557 = __readfsqword(&[4294967272_i64]);
            l.v558 = (__readfsqword(&[4294967280_i64]) as u64);
            return Some(1606);
        }
        1605 => {
            l.v557 = sub_1846ab0(&[l.v555, l.v556, l.v554]);
            l.v558 = ((l.v653 as i64) as u64);
            let _ = __writefsqword(&[4294967280_i64, (l.v653 as i64)]);
            let _ = __writefsbyte(&[4294967288_i64, 1_i64]);
            return Some(1606);
        }
        1606 => {
            let _ = __writefsqword(&[4294967272_i64, (l.v557.wrapping_add(2_i64))]);
            l.v973 = (0_i64 as i128);
            l.v1098 = (0_i64 as i128);
            let _ = memset(&[l.v1073, 0_i64, 0_i64]);
            let _ = ((l.v1009.wrapping_add(0_i64)), 2_i64);
            let _ = ((l.v1009.wrapping_add(39_i64)), 0_i64);
            let _ = ((l.v1009.wrapping_add(40_i64)), 1_i64);
            let _ = ((l.v1009.wrapping_add(41_i64)), 0_i64);
            let _ = ((l.v1009.wrapping_add(43_i64)), 8_i64);
            let _ = ((l.v1009.wrapping_add(44_i64)), 0_i64);
            let _ = ((l.v1009.wrapping_add(46_i64)), -2_i64);
            let _ = ((l.v1009.wrapping_add(49_i64)), 1_i64);
            let _ = (((l.v978 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = memset(&[(l.v1009.wrapping_add(50_i64)), 0_i64, 48_i64]);
            let _ = ((l.v1028 as i64), -1_i64);
            let _ = (BYTE8(&[(l.v1029 as i64)]), 0_i64);
            let _ = memcpy(&[l.v979, l.v1103, 280_i64]);
            let _ = ((l.v1069.wrapping_add(51_i64)), ((l.v663 as i64).wrapping_add(0_i64)));
            let _ = (l.v1070, 0_i64);
            let _ = ((l.v1070.wrapping_add(2_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v1070.wrapping_add(4_i64)), l.v557);
            let _ = ((l.v1070.wrapping_add(5_i64)), (l.v558 as i64));
            let _ = (0_i64, 0_i64);
            let _ = ((l.v1072 as i64), (l.v557.wrapping_add(1_i64)));
            let _ = (((l.v1072 as i64).wrapping_add(1_i64)), (l.v558 as i64));
            let _ = ((l.v1085.wrapping_add(0_i64)), 0_i64);
            l.v1086 = 0_i64;
            l.v1087 = (0_i64 as i16);
            let _ = ((l.v980.wrapping_add(26_i64)), 0_i64);
            let _ = ((l.v1085.wrapping_add(7_i64)), 0_i64);
            let _ = ((l.v1013 as i64), 0_i64);
            l.v1074 = (0_i64 as i128);
            let _ = (((l.v1013 as i64).wrapping_add(1_i64)), 4_i64);
            let _ = ((l.v980.wrapping_add(28_i64)), 0_i64);
            let _ = ((l.v980.wrapping_add(30_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = (((0_i64.wrapping_add(5_i64)).wrapping_add(3_i64)), 0_i64);
            let _ = (l.v1014, 0_i64);
            l.v1075 = (0_i64 as i128);
            let _ = ((l.v1014.wrapping_add(16_i64)), 1_i64);
            let _ = (l.v1015, 0_i64);
            let _ = ((l.v1015.wrapping_add(16_i64)), 4_i64);
            l.v1016 = 0_i64;
            let _ = ((l.v1030.wrapping_add(0_i64)), -1_i64);
            l.v982 = 0_i64;
            l.v1076 = (0_i64 as i128);
            let _ = memset(&[l.v1077, 0_i64, 0_i64]);
            l.v1089 = (0_i64 as i8);
            l.v1088 = (0_i64 as u32);
            l.v1061 = ((((((l.v1061 as i64) >> 8) << 8) | ((-1_i64 as u8) as i64))) as i128);
            let _ = ((l.v1031 as i64), -1_i64);
            let _ = (((l.v1032 as i64).wrapping_add(1_i64)), -1_i64);
            let _ = ((l.v1034 as i64), 0_i64);
            let _ = (WORD4(&[(l.v1034 as i64)]), 0_i64);
            let _ = ((l.v1035.wrapping_add(0_i64)), -1_i64);
            let _ = ((l.v1035.wrapping_add(3_i64)), -1_i64);
            let _ = ((l.v1036 as i64), 0_i64);
            let _ = (WORD4(&[(l.v1036 as i64)]), 0_i64);
            let _ = ((l.v1009.wrapping_add(56_i64)), 2_i64);
            let _ = ((l.v1017 as i64), 0_i64);
            let _ = (((l.v1017 as i64).wrapping_add(1_i64)), 8_i64);
            l.v1018 = 0_i64;
            let _ = ((l.v983 as i64), 0_i64);
            let _ = ((l.v984 as i64), 0_i64);
            let _ = (((l.v985 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v986 as i64).wrapping_add(1_i64)), -1_i64);
            l.v988 = (((((l.v988 as i64) >> 32) << 32) | ((1_i64 as u32) as i64)));
            let _ = ((((l.v1069.wrapping_add(0_i64)) as u8) as i64), -1_i64);
            let _ = ((l.v1037 as i64), -1_i64);
            let _ = ((l.v1039 as i64), -1_i64);
            let _ = ((l.v1010 as i64), 2_i64);
            let _ = ((l.v1041 as i64), -1_i64);
            l.v1057 = ((((((l.v1057 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as i128);
            let _ = ((l.v1019 as i64), 0_i64);
            let _ = (((l.v1019 as i64).wrapping_add(1_i64)), 1_i64);
            l.v1020 = 0_i64;
            let _ = ((l.v1043 as i64), -1_i64);
            let _ = ((l.v1045 as i64), -1_i64);
            l.v989 = 0_i64;
            l.v1090 = (0_i64 as i32);
            l.v1091 = (0_i64 as i8);
            let _ = ((0_i64.wrapping_add(2_i64)), -1_i64);
            l.v990 = 0_i64;
            l.v991 = 0_i64;
            l.v992 = 0_i64;
            l.v993 = 0_i64;
            let _ = ((l.v994 as i64), 0_i64);
            let _ = ((l.v996 as i64), 0_i64);
            l.v998 = 0_i64;
            l.v999 = 0_i64;
            l.v1000 = 0_i64;
            l.v1078 = (0_i64 as i128);
            let _ = memset(&[l.v1092, 0_i64, 0_i64]);
            let _ = ((l.v1054 as i64), -2_i64);
            l.v1095 = (0_i64 as i8);
            l.v1047 = -1_i64;
            l.v1079 = 0_i64;
            let _ = ((((l.v1056.wrapping_add(24_i64)) as u8) as i64), 2_i64);
            l.v1001 = 0_i64;
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            l.v1080 = (0_i64 as i128);
            let _ = ((0_i64.wrapping_add(1_i64)), 8_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v973 as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), 8_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v1098 as i64));
            let _ = ((0_i64.wrapping_add(3_i64)), 8_i64);
            let _ = ((l.v1023 as i64), 0_i64);
            l.v1024 = ((((((l.v1024 as i64) >> 8) << 8) | ((2_i64 as u8) as i64))) as i128);
            let _ = (DWORD2(&[(l.v1024 as i64)]), 0_i64);
            let _ = ((l.v1002 as i64), 0_i64);
            l.v1081 = 0_i64;
            let _ = ((l.v1004 as i64), 0_i64);
            let _ = ((l.v1026 as i64), 0_i64);
            let _ = (((l.v1026 as i64).wrapping_add(1_i64)), 1_i64);
            l.v1027 = 0_i64;
            l.v1006 = 0_i64;
            l.v1007 = 0_i64;
            let _ = ((((l.v1056.wrapping_add(22_i64)) as u32) as i64), 0_i64);
            l.v1093 = 0_i64;
            l.v1083 = (0_i64 as i128);
            l.v1082 = (0_i64 as i128);
            l.v1084 = 0_i64;
            let _ = ((l.v1048 as i64), -1_i64);
            l.v1059 = ((((((l.v1059 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as i128);
            let _ = ((l.v1050 as i64), -1_i64);
            l.v1096 = (0_i64 as i8);
            l.v1008 = 0_i64;
            l.v1094 = (0_i64 as i32);
            let _ = ((l.v1056.wrapping_add(1_i64)), -3_i64);
            l.v815 = (l.v1073.wrapping_add(0_i64));
            l.v856 = (l.v1073.wrapping_add(5_i64));
            let _ = (0_i64, (l.v1073.wrapping_add(1_i64)));
            let _ = memcpy(&[(l.v973 as i64), l.v1009, 448_i64]);
            l.v773 = ((l.v1028 as i64) as i128);
            l.v774 = ((l.v1029 as i64) as i128);
            let _ = memcpy(&[l.v977, l.v1101, 272_i64]);
            let _ = qmemcpy(&[l.v853, l.v1070, 48_i64]);
            let _ = (0_i64, 0_i64);
            l.v865 = ((l.v1072 as i64) as i128);
            let _ = qmemcpy(&[l.v733, l.v1085, 28_i64]);
            l.v908 = ((l.v1074 as i64) as i128);
            l.v786 = l.v1014;
            l.v785 = ((l.v1013 as i64) as i128);
            l.v814 = (l.v1075 as i64);
            let _ = (0_i64, 0_i64);
            l.v813 = ((l.v1075 as i64).wrapping_add(1_i64));
            l.v783 = ((l.v1014.wrapping_add(8_i64)) as i128);
            l.v784 = l.v1015;
            l.v781 = ((l.v1015.wrapping_add(8_i64)) as i128);
            l.v782 = l.v1016;
            let _ = qmemcpy(&[l.v852, l.v1030, 56_i64]);
            l.v906 = ((l.v1076 as i64) as i128);
            l.v812 = (l.v1077.wrapping_add(0_i64));
            l.v905 = ((l.v1077.wrapping_add(1_i64)) as i128);
            l.v907 = ((l.v1088 as i64) as i128);
            l.v559 = ((l.v1089 as i64) as i8);
            l.v811 = (l.v1077.wrapping_add(3_i64));
            l.v851 = ((l.v1068 as i64) as i128);
            l.v850 = ((l.v1067 as i64) as i128);
            l.v849 = ((l.v1066 as i64) as i128);
            l.v848 = ((l.v1065 as i64) as i128);
            l.v847 = ((l.v1064 as i64) as i128);
            l.v846 = ((l.v1063 as i64) as i128);
            l.v845 = ((l.v1062 as i64) as i128);
            l.v844 = ((l.v1061 as i64) as i128);
            l.v861 = ((l.v1034 as i64) as i128);
            l.v860 = ((l.v1033 as i64) as i128);
            l.v859 = ((l.v1032 as i64) as i128);
            l.v858 = ((l.v1031 as i64) as i128);
            l.v868 = ((l.v1036 as i64) as i128);
            let _ = qmemcpy(&[l.v867, l.v1035, 0_i64]);
            l.v780 = l.v1018;
            l.v779 = ((l.v1017 as i64) as i128);
            l.v739 = l.v988;
            l.v738 = ((l.v987 as i64) as i128);
            l.v737 = ((l.v986 as i64) as i128);
            l.v736 = ((l.v985 as i64) as i128);
            l.v735 = ((l.v984 as i64) as i128);
            l.v734 = ((l.v983 as i64) as i128);
            let _ = memcpy(&[(l.v1098 as i64), l.v1069, 408_i64]);
            l.v771 = ((l.v1037 as i64) as i128);
            l.v772 = l.v1038;
            l.v769 = ((l.v1039 as i64) as i128);
            l.v770 = l.v1040;
            l.v560 = (_mm_loadu_si128(&[(l.v1011 as i64)]) as i128);
            l.v561 = (_mm_loadu_si128(&[l.v1012]) as i128);
            let _ = (l.v727, (l.v1010 as i64));
            let _ = ((l.v727.wrapping_add(2_i64)), (l.v560 as i64));
            let _ = ((l.v727.wrapping_add(4_i64)), (l.v561 as i64));
            l.v728 = ((l.v1012.wrapping_add(1_i64)) as i128);
            l.v729 = ((l.v1012.wrapping_add(2_i64)) as i128);
            l.v730 = ((l.v1012.wrapping_add(3_i64)) as i128);
            l.v731 = ((l.v1012.wrapping_add(4_i64)) as i128);
            l.v732 = ((l.v1012.wrapping_add(5_i64)) as i128);
            l.v768 = l.v1042;
            l.v767 = ((l.v1041 as i64) as i128);
            let _ = ((l.v866.wrapping_add(7_i64)), (l.v1057 as i64));
            let _ = ((l.v866.wrapping_add(23_i64)), (l.v1058 as i64));
            l.v777 = ((l.v1019 as i64) as i128);
            l.v778 = l.v1020;
            l.v765 = ((l.v1043 as i64) as i128);
            l.v766 = l.v1044;
            l.v764 = l.v1046;
            l.v763 = ((l.v1045 as i64) as i128);
            l.v758 = l.v1053;
            let _ = (0_i64, 0_i64);
            l.v794 = l.v995;
            l.v793 = ((l.v994 as i64) as i128);
            l.v792 = l.v997;
            l.v791 = ((l.v996 as i64) as i128);
            l.v810 = ((l.v1078 as i64).wrapping_add(1_i64));
            l.v904 = ((l.v1092.wrapping_add(1_i64)) as i128);
            l.v756 = l.v1055;
            l.v755 = ((l.v1054 as i64) as i128);
            let _ = memcpy(&[l.v869, l.v1047, 0_i64]);
            l.v809 = ((l.v1080 as i64).wrapping_add(1_i64));
            let _ = (0_i64, 0_i64);
            let _ = (0_i64, 0_i64);
            l.v742 = ((l.v1023 as i64) as i128);
            l.v743 = ((l.v1024 as i64) as i128);
            l.v744 = l.v1025;
            l.v789 = ((l.v1002 as i64) as i128);
            l.v790 = l.v1003;
            l.v788 = l.v1005;
            l.v787 = ((l.v1004 as i64) as i128);
            l.v775 = ((l.v1026 as i64) as i128);
            l.v776 = l.v1027;
            l.v751 = (0_i64 as i128);
            l.v752 = 0_i64;
            l.v761 = ((l.v1048 as i64) as i128);
            l.v762 = l.v1049;
            l.v753 = ((l.v1059 as i64) as i128);
            l.v754 = ((l.v1060 as i64) as i128);
            l.v760 = l.v1051;
            l.v759 = ((l.v1050 as i64) as i128);
            let _ = memcpy(&[l.v887, l.v1056, 176_i64]);
            l.v562 = malloc(&[48_i64]);
            return Some(if (l.v562 != 0_i64) { 1607 } else { 1618 });
        }
        1607 => {
            l.v566 = l.v562;
            let _ = ((l.v562.wrapping_add(1_i64)), 0_i64);
            let _ = (l.v562, 1_i64);
            let _ = ((l.v562.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v562.wrapping_add(4_i64)), 8_i64);
            let _ = ((l.v562.wrapping_add(5_i64)), 0_i64);
            l.v567 = l.v709;
            l.v568 = (l.v677 as u64);
            return Some(if (__readfsbyte(&[4294967288_i64]) == 1_i64) { 1608 } else { 1609 });
        }
        1608 => {
            l.v569 = __readfsqword(&[4294967272_i64]);
            l.v570 = (__readfsqword(&[4294967280_i64]) as u64);
            return Some(1610);
        }
        1609 => {
            l.v569 = sub_1846ab0(&[l.v564, l.v565, l.v563]);
            l.v570 = ((l.v654 as i64) as u64);
            let _ = __writefsqword(&[4294967280_i64, (l.v654 as i64)]);
            let _ = __writefsbyte(&[4294967288_i64, 1_i64]);
            return Some(1610);
        }
        1610 => {
            l.v664 = l.v569;
            let _ = __writefsqword(&[4294967272_i64, (l.v569.wrapping_add(4_i64))]);
            l.v571 = malloc(&[48_i64]);
            return Some(if (l.v571 != 0_i64) { 1611 } else { 1617 });
        }
        1611 => {
            let _ = ((l.v571.wrapping_add(1_i64)), 0_i64);
            let _ = (l.v571, 1_i64);
            let _ = ((l.v571.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v571.wrapping_add(4_i64)), 8_i64);
            l.v808 = l.v571;
            let _ = ((l.v571.wrapping_add(5_i64)), 0_i64);
            l.v572 = malloc(&[48_i64]);
            return Some(if (l.v572 != 0_i64) { 1612 } else { 1616 });
        }
        1612 => {
            l.v806 = l.v566;
            l.v807 = ((l.v570 as i64) as u64);
            let _ = ((l.v572.wrapping_add(1_i64)), 0_i64);
            let _ = (l.v572, 1_i64);
            let _ = ((l.v572.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v572.wrapping_add(4_i64)), 8_i64);
            l.v805 = (l.v572 as u64);
            let _ = ((l.v572.wrapping_add(5_i64)), 0_i64);
            l.v573 = malloc(&[48_i64]);
            return Some(if (l.v573 != 0_i64) { 1613 } else { 1615 });
        }
        1613 => {
            l.v574 = l.v573;
            l.v575 = l.v841;
            let _ = ((l.v841.wrapping_add(11568_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(11584_i64)), -1_i64);
            let _ = ((l.v575.wrapping_add(11608_i64)), -1_i64);
            let _ = ((l.v575.wrapping_add(11616_i64)), l.v708);
            let _ = ((l.v575.wrapping_add(11624_i64)), l.v701);
            let _ = ((l.v575.wrapping_add(11632_i64)), l.v682);
            let _ = ((l.v575.wrapping_add(11640_i64)), l.v567);
            let _ = ((l.v575.wrapping_add(11648_i64)), l.v683);
            let _ = ((l.v575.wrapping_add(11656_i64)), -1_i64);
            let _ = ((l.v575.wrapping_add(11664_i64)), l.v707);
            let _ = ((l.v575.wrapping_add(11672_i64)), l.v700);
            let _ = ((l.v575.wrapping_add(11680_i64)), -1_i64);
            let _ = ((l.v575.wrapping_add(11688_i64)), l.v706);
            let _ = ((l.v575.wrapping_add(11696_i64)), l.v698);
            let _ = ((l.v575.wrapping_add(11704_i64)), -1_i64);
            let _ = ((l.v575.wrapping_add(11712_i64)), l.v705);
            let _ = ((l.v575.wrapping_add(11720_i64)), l.v697);
            l.v576 = (l.v678 as u64);
            let _ = ((l.v575.wrapping_add(11728_i64)), l.v678);
            let _ = ((l.v575.wrapping_add(11736_i64)), l.v699);
            let _ = ((l.v575.wrapping_add(11744_i64)), (l.v576 as i64));
            let _ = ((l.v575.wrapping_add(11752_i64)), (l.v568 as i64));
            let _ = ((l.v575.wrapping_add(11760_i64)), l.v704);
            let _ = ((l.v575.wrapping_add(11768_i64)), (l.v568 as i64));
            let _ = ((l.v575.wrapping_add(11776_i64)), -1_i64);
            let _ = ((l.v575.wrapping_add(11784_i64)), l.v840);
            let _ = ((l.v575.wrapping_add(11792_i64)), l.v696);
            let _ = ((l.v575.wrapping_add(11800_i64)), -1_i64);
            let _ = ((l.v575.wrapping_add(11808_i64)), l.v839);
            l.v696 = ((l.v666 as i64).wrapping_add(1_i64));
            let _ = ((l.v575.wrapping_add(11816_i64)), l.v724);
            l.v704 = ((l.v666 as i64).wrapping_add(2_i64));
            let _ = ((l.v575.wrapping_add(11824_i64)), -1_i64);
            let _ = ((l.v575.wrapping_add(11832_i64)), l.v838);
            l.v705 = ((l.v666 as i64).wrapping_add(3_i64));
            let _ = ((l.v575.wrapping_add(11840_i64)), l.v723);
            l.v697 = ((l.v666 as i64).wrapping_add(4_i64));
            let _ = ((l.v575.wrapping_add(11848_i64)), -1_i64);
            let _ = ((l.v575.wrapping_add(11856_i64)), l.v837);
            l.v706 = ((l.v666 as i64).wrapping_add(5_i64));
            let _ = ((l.v575.wrapping_add(11864_i64)), l.v722);
            l.v698 = ((l.v666 as i64).wrapping_add(6_i64));
            let _ = ((l.v575.wrapping_add(11872_i64)), -1_i64);
            let _ = ((l.v575.wrapping_add(11880_i64)), l.v836);
            l.v699 = ((l.v662 as i64).wrapping_add(1_i64));
            let _ = ((l.v575.wrapping_add(11888_i64)), l.v721);
            l.v707 = ((l.v662 as i64).wrapping_add(2_i64));
            let _ = ((l.v575.wrapping_add(11896_i64)), -1_i64);
            let _ = ((l.v575.wrapping_add(11904_i64)), l.v835);
            l.v700 = ((l.v666 as i64).wrapping_add(7_i64));
            let _ = ((l.v575.wrapping_add(11912_i64)), l.v720);
            l.v577 = l.v817;
            let _ = ((l.v575.wrapping_add(11920_i64)), -1_i64);
            let _ = ((l.v575.wrapping_add(11928_i64)), l.v834);
            l.v683 = (l.v577.wrapping_add(3_i64));
            let _ = ((l.v575.wrapping_add(11936_i64)), l.v719);
            l.v709 = (l.v577.wrapping_add(2_i64));
            let _ = ((l.v575.wrapping_add(11944_i64)), -1_i64);
            let _ = ((l.v575.wrapping_add(11952_i64)), l.v833);
            l.v701 = (l.v577.wrapping_add(1_i64));
            let _ = ((l.v575.wrapping_add(11960_i64)), l.v718);
            l.v708 = (l.v577.wrapping_add(12_i64));
            let _ = ((l.v575.wrapping_add(11968_i64)), -1_i64);
            let _ = ((l.v575.wrapping_add(11992_i64)), -1_i64);
            let _ = ((l.v575.wrapping_add(12016_i64)), -1_i64);
            let _ = ((l.v575.wrapping_add(12040_i64)), -1_i64);
            let _ = ((l.v575.wrapping_add(12064_i64)), l.v684);
            let _ = ((l.v575.wrapping_add(12072_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(12076_i64)), l.v692);
            l.v682 = (l.v664.wrapping_add(1_i64));
            let _ = (l.v574, 1_i64);
            let _ = ((l.v574.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v574.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v574.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v574.wrapping_add(4_i64)), 4_i64);
            let _ = ((l.v574.wrapping_add(5_i64)), 0_i64);
            l.v725 = (0_i64 as i128);
            l.v726 = 0_i64;
            l.v795 = (0_i64 as i128);
            l.v796 = (0_i64 as i128);
            let _ = memset(&[(0_i64.wrapping_add(1_i64)), 0_i64, 24_i64]);
            l.v804 = (0_i64 as i128);
            l.v803 = (0_i64 as i128);
            l.v802 = (0_i64 as i128);
            l.v801 = (0_i64 as i128);
            l.v800 = (0_i64 as i128);
            let _ = ((l.v575.wrapping_add(12077_i64)), 1_i64);
            let _ = ((l.v575.wrapping_add(56_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(48_i64)), 2_i64);
            l.v692 = (l.v661.wrapping_add(1_i64));
            l.v678 = (l.v664.wrapping_add(3_i64));
            l.v677 = (l.v664.wrapping_add(2_i64));
            l.v684 = l.v574;
            let _ = memcpy(&[(l.v575.wrapping_add(12080_i64)), 0_i64, 26368_i64]);
            let _ = ((l.v575.wrapping_add(57440_i64)), 2_i64);
            let _ = ((l.v575.wrapping_add(70304_i64)), 2_i64);
            let _ = ((l.v575.wrapping_add(85272_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(84488_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(l.v575)), 8_i64);
            let _ = ((l.v575.wrapping_add(84504_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(84532_i64)), 2_i64);
            let _ = ((l.v575.wrapping_add(84533_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(38448_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(38464_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(38480_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(38488_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(38496_i64)), (l.v968 as i64));
            let _ = ((l.v575.wrapping_add(38512_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(38520_i64)), (l.v967 as i64));
            let _ = ((l.v575.wrapping_add(38536_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(38544_i64)), (l.v966 as i64));
            let _ = ((l.v575.wrapping_add(38560_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(38568_i64)), (l.v965 as i64));
            let _ = ((l.v575.wrapping_add(38584_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(38592_i64)), (l.v964 as i64));
            let _ = ((l.v575.wrapping_add(38608_i64)), 1_i64);
            let _ = ((l.v575.wrapping_add(38616_i64)), (l.v963 as i64));
            let _ = ((l.v575.wrapping_add(38632_i64)), 1_i64);
            let _ = ((l.v575.wrapping_add(38640_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(38648_i64)), -9223372036854775808_i64);
            let _ = ((l.v575.wrapping_add(38688_i64)), -9223372036854775808_i64);
            l.v578 = ((l.v962 as i64) as i128);
            let _ = qmemcpy(&[(l.v575.wrapping_add(38696_i64)), l.v961, 48_i64]);
            let _ = ((l.v575.wrapping_add(38744_i64)), (l.v578 as i64));
            let _ = ((l.v575.wrapping_add(38760_i64)), (l.v666 as i64));
            l.v579 = ((l.v828 as i64) as u64);
            let _ = ((l.v575.wrapping_add(38768_i64)), (l.v828 as i64));
            let _ = ((l.v575.wrapping_add(38792_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v575.wrapping_add(38776_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(38808_i64)), l.v696);
            let _ = ((l.v575.wrapping_add(38816_i64)), (l.v579 as i64));
            let _ = ((l.v575.wrapping_add(38824_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(38840_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v575.wrapping_add(38856_i64)), l.v704);
            let _ = ((l.v575.wrapping_add(38864_i64)), (l.v579 as i64));
            let _ = ((l.v575.wrapping_add(38888_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v575.wrapping_add(38872_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(38904_i64)), l.v705);
            let _ = ((l.v575.wrapping_add(38912_i64)), (l.v579 as i64));
            let _ = ((l.v575.wrapping_add(38936_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v575.wrapping_add(38920_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(38952_i64)), l.v697);
            let _ = ((l.v575.wrapping_add(38960_i64)), (l.v579 as i64));
            let _ = ((l.v575.wrapping_add(38984_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v575.wrapping_add(38968_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(39000_i64)), l.v706);
            let _ = ((l.v575.wrapping_add(39008_i64)), (l.v579 as i64));
            let _ = ((l.v575.wrapping_add(39032_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v575.wrapping_add(39016_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(39048_i64)), l.v698);
            let _ = ((l.v575.wrapping_add(39056_i64)), (l.v579 as i64));
            let _ = ((l.v575.wrapping_add(39064_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(39088_i64)), l.v886);
            let _ = ((l.v575.wrapping_add(39072_i64)), (l.v885 as i64));
            let _ = ((l.v575.wrapping_add(39096_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(39104_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(39152_i64)), (l.v903.wrapping_add(47_i64)));
            l.v580 = (l.v903 as i128);
            l.v581 = ((l.v903.wrapping_add(16_i64)) as i128);
            let _ = ((l.v575.wrapping_add(39137_i64)), (l.v903.wrapping_add(32_i64)));
            let _ = ((l.v575.wrapping_add(39121_i64)), (l.v581 as i64));
            let _ = ((l.v575.wrapping_add(39105_i64)), (l.v580 as i64));
            let _ = ((l.v575.wrapping_add(39160_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(39200_i64)), (l.v896.wrapping_add(4_i64)));
            l.v582 = (l.v896 as i128);
            let _ = ((l.v575.wrapping_add(39184_i64)), (l.v896.wrapping_add(2_i64)));
            let _ = ((l.v575.wrapping_add(39168_i64)), (l.v582 as i64));
            let _ = ((l.v575.wrapping_add(39208_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(39216_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(39224_i64)), (l.v960 as i64));
            let _ = ((l.v575.wrapping_add(39240_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(39248_i64)), (l.v959 as i64));
            let _ = ((l.v575.wrapping_add(39264_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(39272_i64)), (l.v958 as i64));
            let _ = ((l.v575.wrapping_add(39288_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(39296_i64)), (l.v957 as i64));
            let _ = ((l.v575.wrapping_add(39312_i64)), 4_i64);
            let _ = ((l.v575.wrapping_add(39320_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(39344_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v575.wrapping_add(39328_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(39360_i64)), l.v681);
            let _ = ((l.v575.wrapping_add(39368_i64)), (l.v579 as i64));
            let _ = ((l.v575.wrapping_add(39376_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(39392_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(39400_i64)), (l.v956 as i64));
            let _ = ((l.v575.wrapping_add(39416_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(39424_i64)), (l.v955 as i64));
            let _ = ((l.v575.wrapping_add(39440_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(39448_i64)), (l.v954 as i64));
            let _ = ((l.v575.wrapping_add(39464_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(39472_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(39496_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(39520_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(39536_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(39560_i64)), l.v884);
            let _ = ((l.v575.wrapping_add(39544_i64)), (l.v883 as i64));
            let _ = ((l.v575.wrapping_add(39584_i64)), l.v882);
            let _ = ((l.v575.wrapping_add(39568_i64)), (l.v881 as i64));
            let _ = ((l.v575.wrapping_add(39592_i64)), 10000_i64);
            let _ = ((l.v575.wrapping_add(39600_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(39602_i64)), 1_i64);
            l.v583 = ((l.v951 as i64) as i128);
            l.v584 = ((l.v952 as i64) as i128);
            let _ = ((l.v575.wrapping_add(39640_i64)), (l.v953 as i64));
            let _ = ((l.v575.wrapping_add(39624_i64)), (l.v584 as i64));
            let _ = ((l.v575.wrapping_add(39608_i64)), (l.v583 as i64));
            let _ = qmemcpy(&[(l.v575.wrapping_add(39656_i64)), l.v880, 24_i64]);
            let _ = ((l.v575.wrapping_add(39744_i64)), (l.v746.wrapping_add(6_i64)));
            l.v585 = ((l.v745 as i64) as i128);
            l.v586 = (l.v746 as i128);
            l.v587 = ((l.v746.wrapping_add(2_i64)) as i128);
            let _ = ((l.v575.wrapping_add(39728_i64)), (l.v746.wrapping_add(4_i64)));
            let _ = ((l.v575.wrapping_add(39712_i64)), (l.v587 as i64));
            let _ = ((l.v575.wrapping_add(39696_i64)), (l.v586 as i64));
            let _ = ((l.v575.wrapping_add(39680_i64)), (l.v585 as i64));
            let _ = ((l.v575.wrapping_add(39752_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(39760_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(39812_i64)), (l.v891.wrapping_add(6_i64)));
            l.v588 = (l.v891 as i128);
            l.v589 = ((l.v891.wrapping_add(2_i64)) as i128);
            let _ = ((l.v575.wrapping_add(39796_i64)), (l.v891.wrapping_add(4_i64)));
            let _ = ((l.v575.wrapping_add(39780_i64)), (l.v589 as i64));
            let _ = ((l.v575.wrapping_add(39764_i64)), (l.v588 as i64));
            l.v590 = (0_i64 as i128);
            l.v591 = ((0_i64.wrapping_add(2_i64)) as i128);
            let _ = ((l.v575.wrapping_add(39848_i64)), (l.v950 as i64));
            let _ = ((l.v575.wrapping_add(39832_i64)), (l.v591 as i64));
            let _ = ((l.v575.wrapping_add(39816_i64)), (l.v590 as i64));
            l.v592 = ((l.v946 as i64) as i128);
            l.v593 = ((l.v947 as i64) as i128);
            let _ = ((l.v575.wrapping_add(39896_i64)), (l.v948 as i64));
            let _ = ((l.v575.wrapping_add(39880_i64)), (l.v593 as i64));
            let _ = ((l.v575.wrapping_add(39864_i64)), (l.v592 as i64));
            let _ = ((l.v575.wrapping_add(39912_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(39920_i64)), (l.v945 as i64));
            let _ = ((l.v575.wrapping_add(39936_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(39944_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(39960_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(39976_i64)), -1_i64);
            let _ = ((l.v575.wrapping_add(40000_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(40008_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(40016_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(40024_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(40048_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(40064_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(40072_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(40080_i64)), (l.v944 as i64));
            let _ = ((l.v575.wrapping_add(40096_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(40104_i64)), (l.v943 as i64));
            let _ = ((l.v575.wrapping_add(40120_i64)), 4_i64);
            let _ = ((l.v575.wrapping_add(40128_i64)), (l.v942 as i64));
            let _ = ((l.v575.wrapping_add(40144_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(40152_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(40176_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v575.wrapping_add(40160_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(40192_i64)), (l.v662 as i64));
            l.v594 = (l.v671 as i64);
            let _ = ((l.v575.wrapping_add(40200_i64)), (l.v671 as i64));
            let _ = ((l.v575.wrapping_add(40224_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v575.wrapping_add(40208_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(40240_i64)), l.v699);
            let _ = ((l.v575.wrapping_add(40248_i64)), l.v594);
            let _ = ((l.v575.wrapping_add(40272_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v575.wrapping_add(40256_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(40288_i64)), l.v707);
            let _ = ((l.v575.wrapping_add(40296_i64)), l.v594);
            let _ = ((l.v575.wrapping_add(40304_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(40306_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(40312_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(40328_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(40344_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(40360_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(40384_i64)), l.v879);
            let _ = ((l.v575.wrapping_add(40368_i64)), (l.v878 as i64));
            l.v595 = (0_i64 as i128);
            let _ = ((l.v575.wrapping_add(40408_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v575.wrapping_add(40392_i64)), (l.v595 as i64));
            let _ = qmemcpy(&[(l.v575.wrapping_add(40424_i64)), l.v877, 24_i64]);
            let _ = qmemcpy(&[(l.v575.wrapping_add(40448_i64)), l.v876, 24_i64]);
            let _ = qmemcpy(&[(l.v575.wrapping_add(40472_i64)), l.v897, 28_i64]);
            let _ = ((l.v575.wrapping_add(40504_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(40512_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(40520_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(40528_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(40536_i64)), (l.v940 as i64));
            let _ = ((l.v575.wrapping_add(40552_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(40560_i64)), (l.v939 as i64));
            let _ = ((l.v575.wrapping_add(40576_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(40584_i64)), (l.v938 as i64));
            let _ = ((l.v575.wrapping_add(40600_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(40608_i64)), (l.v937 as i64));
            let _ = ((l.v575.wrapping_add(40624_i64)), 1_i64);
            let _ = ((l.v575.wrapping_add(40696_i64)), l.v901);
            l.v596 = ((l.v898 as i64) as i128);
            l.v597 = (0_i64 as i128);
            l.v598 = ((0_i64.wrapping_add(2_i64)) as i128);
            let _ = ((l.v575.wrapping_add(40680_i64)), (l.v900 as i64));
            let _ = ((l.v575.wrapping_add(40664_i64)), (l.v598 as i64));
            let _ = ((l.v575.wrapping_add(40648_i64)), (l.v597 as i64));
            let _ = ((l.v575.wrapping_add(40632_i64)), (l.v596 as i64));
            let _ = memcpy(&[(l.v575.wrapping_add(40704_i64)), l.v1102, 160_i64]);
            let _ = ((l.v575.wrapping_add(40872_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(40888_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(40904_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(40905_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(40906_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(40912_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(40920_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(40928_i64)), (l.v874 as i64));
            let _ = ((l.v575.wrapping_add(40944_i64)), l.v875);
            let _ = ((l.v575.wrapping_add(40952_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(40960_i64)), (l.v936 as i64));
            let _ = ((l.v575.wrapping_add(40976_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(40984_i64)), (l.v935 as i64));
            let _ = ((l.v575.wrapping_add(41000_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(41008_i64)), (l.v934 as i64));
            let _ = ((l.v575.wrapping_add(41024_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(41032_i64)), (l.v933 as i64));
            let _ = ((l.v575.wrapping_add(41048_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(41056_i64)), (l.v932 as i64));
            let _ = ((l.v575.wrapping_add(41072_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(41080_i64)), (l.v931 as i64));
            let _ = ((l.v575.wrapping_add(41096_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(41104_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(41112_i64)), -1_i64);
            let _ = ((l.v575.wrapping_add(41136_i64)), -1_i64);
            let _ = ((l.v575.wrapping_add(41232_i64)), 0_i64);
            let _ = qmemcpy(&[(l.v575.wrapping_add(41240_i64)), l.v895, 40_i64]);
            let _ = ((l.v575.wrapping_add(41288_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(41296_i64)), l.v668);
            let _ = ((l.v575.wrapping_add(41304_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(41336_i64)), ((l.v890.wrapping_add(3_i64)).wrapping_add(6_i64)));
            l.v599 = (l.v890 as i128);
            let _ = ((l.v575.wrapping_add(41322_i64)), (l.v890.wrapping_add(2_i64)));
            let _ = ((l.v575.wrapping_add(41306_i64)), (l.v599 as i64));
            let _ = ((l.v575.wrapping_add(41360_i64)), l.v873);
            let _ = ((l.v575.wrapping_add(41344_i64)), (l.v872 as i64));
            let _ = ((l.v575.wrapping_add(41376_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(41384_i64)), (l.v930 as i64));
            let _ = ((l.v575.wrapping_add(41400_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(41424_i64)), l.v871);
            let _ = ((l.v575.wrapping_add(41408_i64)), (l.v870 as i64));
            let _ = qmemcpy(&[(l.v575.wrapping_add(41432_i64)), l.v889, 25_i64]);
            let _ = ((l.v575.wrapping_add(41457_i64)), (l.v689 as i64));
            let _ = ((l.v575.wrapping_add(41461_i64)), (l.v690 as i64));
            let _ = ((l.v575.wrapping_add(41464_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(41480_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(41496_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(41512_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(41528_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(41544_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(41560_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(41576_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(41592_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(41608_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(41624_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(41640_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(41656_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(41672_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(41688_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(41704_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(41720_i64)), 64_i64);
            let _ = ((l.v575.wrapping_add(41728_i64)), l.v667);
            let _ = ((l.v575.wrapping_add(41736_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(41744_i64)), 16_i64);
            let _ = ((l.v575.wrapping_add(41752_i64)), ((l.v679 as i64).wrapping_add(0_i64)));
            let _ = ((l.v575.wrapping_add(41760_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(41768_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(41776_i64)), ((l.v670 as i64).wrapping_add(0_i64)));
            let _ = ((l.v575.wrapping_add(41784_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(41792_i64)), 32_i64);
            let _ = ((l.v575.wrapping_add(41800_i64)), (l.v673 as i64));
            let _ = ((l.v575.wrapping_add(41808_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(41816_i64)), 32_i64);
            let _ = ((l.v575.wrapping_add(41824_i64)), l.v665);
            let _ = ((l.v575.wrapping_add(41832_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(41840_i64)), 64_i64);
            let _ = ((l.v575.wrapping_add(41848_i64)), l.v669);
            let _ = ((l.v575.wrapping_add(41856_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(41864_i64)), 24_i64);
            let _ = ((l.v575.wrapping_add(41872_i64)), ((l.v703 as i64).wrapping_add(0_i64)));
            let _ = ((l.v575.wrapping_add(41880_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(41888_i64)), -1_i64);
            let _ = ((l.v575.wrapping_add(41912_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(41920_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(41924_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(41928_i64)), 256_i64);
            let _ = ((l.v575.wrapping_add(41936_i64)), l.v693);
            let _ = ((l.v575.wrapping_add(41944_i64)), (l.v929 as i64));
            l.v600 = ((l.v893 as i64) as i128);
            let _ = ((l.v575.wrapping_add(41960_i64)), (l.v892 as i64));
            let _ = ((l.v575.wrapping_add(41976_i64)), (l.v600 as i64));
            let _ = ((l.v575.wrapping_add(41992_i64)), l.v894);
            let _ = ((l.v575.wrapping_add(42000_i64)), 4639270566145032192_i64);
            l.v601 = ((l.v927 as i64) as i128);
            l.v602 = ((l.v928 as i64) as i128);
            let _ = ((l.v575.wrapping_add(42008_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(42040_i64)), (l.v601 as i64));
            let _ = ((l.v575.wrapping_add(42056_i64)), (l.v602 as i64));
            let _ = ((l.v575.wrapping_add(42072_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(42088_i64)), _mm_loadh_ps(&[0_i64]));
            let _ = ((l.v575.wrapping_add(42104_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(42116_i64)), (l.v695 as i64));
            let _ = ((l.v575.wrapping_add(42112_i64)), (l.v694 as i64));
            let _ = ((l.v575.wrapping_add(42118_i64)), (l.v674 as i64));
            let _ = ((l.v575.wrapping_add(42120_i64)), (l.v675 as i64));
            let _ = ((l.v575.wrapping_add(42121_i64)), 257_i64);
            let _ = ((l.v575.wrapping_add(42123_i64)), 1_i64);
            l.v603 = ((l.v702.wrapping_add(0_i64)) as i32);
            let _ = ((l.v575.wrapping_add(42127_i64)), (l.v702.wrapping_add(3_i64)));
            let _ = ((l.v575.wrapping_add(42124_i64)), (l.v603 as i64));
            let _ = ((l.v575.wrapping_add(42136_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(42152_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(42168_i64)), 0_i64);
            let _ = memcpy(&[(l.v575.wrapping_add(42176_i64)), (l.v1104 as i64), 472_i64]);
            let _ = ((l.v575.wrapping_add(42648_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(42656_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(42664_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(42672_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(42680_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(42688_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(42696_i64)), (l.v925 as i64));
            let _ = ((l.v575.wrapping_add(42712_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(42720_i64)), (l.v924 as i64));
            let _ = ((l.v575.wrapping_add(42736_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(42744_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(42768_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v575.wrapping_add(42752_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(42784_i64)), l.v700);
            let _ = ((l.v575.wrapping_add(42792_i64)), (l.v579 as i64));
            let _ = ((l.v575.wrapping_add(42800_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(42808_i64)), 1_i64);
            let _ = ((l.v575.wrapping_add(42816_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(42824_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(42832_i64)), (l.v923 as i64));
            let _ = ((l.v575.wrapping_add(42848_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(42856_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(42864_i64)), 1_i64);
            let _ = ((l.v575.wrapping_add(42872_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(42880_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(42888_i64)), (l.v922 as i64));
            let _ = ((l.v575.wrapping_add(42904_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(42912_i64)), (l.v921 as i64));
            let _ = ((l.v575.wrapping_add(42928_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(42936_i64)), (l.v920 as i64));
            let _ = ((l.v575.wrapping_add(42952_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(42960_i64)), 4_i64);
            let _ = ((l.v575.wrapping_add(42968_i64)), (l.v919 as i64));
            let _ = ((l.v575.wrapping_add(42984_i64)), 4_i64);
            let _ = ((l.v575.wrapping_add(42992_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(43000_i64)), 128_i64);
            let _ = ((l.v575.wrapping_add(43008_i64)), l.v827);
            let _ = ((l.v575.wrapping_add(43016_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(43024_i64)), 1_i64);
            let _ = ((l.v575.wrapping_add(43032_i64)), l.v826);
            let _ = ((l.v575.wrapping_add(43040_i64)), 1_i64);
            let _ = ((l.v575.wrapping_add(43048_i64)), 1_i64);
            let _ = ((l.v575.wrapping_add(43056_i64)), l.v830);
            let _ = ((l.v575.wrapping_add(43064_i64)), 1_i64);
            let _ = ((l.v575.wrapping_add(43072_i64)), 1_i64);
            let _ = ((l.v575.wrapping_add(43080_i64)), ((l.v686 as i64).wrapping_add(0_i64)));
            let _ = ((l.v575.wrapping_add(43088_i64)), 1_i64);
            let _ = ((l.v575.wrapping_add(43096_i64)), 0_i64);
            let _ = qmemcpy(&[(l.v575.wrapping_add(43097_i64)), l.v902, 31_i64]);
            let _ = ((l.v575.wrapping_add(43128_i64)), (l.v918 as i64));
            let _ = ((l.v575.wrapping_add(43144_i64)), 1_i64);
            let _ = ((l.v575.wrapping_add(43146_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(43152_i64)), 16_i64);
            let _ = ((l.v575.wrapping_add(43160_i64)), l.v680);
            let _ = ((l.v575.wrapping_add(43168_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(43184_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(43192_i64)), (l.v917 as i64));
            let _ = ((l.v575.wrapping_add(43208_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(43216_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(43232_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(43240_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(43248_i64)), -9223372036854775808_i64);
            let _ = ((l.v575.wrapping_add(43288_i64)), -9223372036854775808_i64);
            let _ = ((l.v575.wrapping_add(43328_i64)), -9223372036854775808_i64);
            let _ = ((l.v575.wrapping_add(43368_i64)), -9223372036854775808_i64);
            let _ = ((l.v575.wrapping_add(43408_i64)), -9223372036854775808_i64);
            let _ = ((l.v575.wrapping_add(43448_i64)), -1_i64);
            let _ = ((l.v575.wrapping_add(43480_i64)), l.v824);
            let _ = ((l.v575.wrapping_add(43488_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(43512_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v575.wrapping_add(43496_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(43528_i64)), ((l.v711 as i64).wrapping_add(0_i64)));
            let _ = ((l.v575.wrapping_add(43536_i64)), (l.v685 as i64));
            let _ = ((l.v575.wrapping_add(43544_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(43552_i64)), (l.v672 as i64));
            let _ = ((l.v575.wrapping_add(43560_i64)), (l.v916 as i64));
            l.v604 = ((l.v913 as i64) as i128);
            l.v605 = ((l.v914 as i64) as i128);
            let _ = ((l.v575.wrapping_add(43608_i64)), (l.v915 as i64));
            let _ = ((l.v575.wrapping_add(43592_i64)), (l.v605 as i64));
            let _ = ((l.v575.wrapping_add(43576_i64)), (l.v604 as i64));
            l.v606 = ((l.v911 as i64) as i128);
            let _ = ((l.v575.wrapping_add(43640_i64)), (l.v912 as i64));
            let _ = ((l.v575.wrapping_add(43624_i64)), (l.v606 as i64));
            l.v607 = ((l.v909 as i64) as i128);
            let _ = ((l.v575.wrapping_add(43672_i64)), (l.v910 as i64));
            let _ = ((l.v575.wrapping_add(43656_i64)), (l.v607 as i64));
            let _ = ((l.v575.wrapping_add(43696_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(43688_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(43700_i64)), 1_i64);
            let _ = ((l.v575.wrapping_add(43705_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(43701_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(l.v575)), -1_i64);
            let _ = ((l.v575.wrapping_add(84120_i64)), 16_i64);
            let _ = ((l.v575.wrapping_add(84128_i64)), l.v831);
            let _ = ((0_i64.wrapping_add(l.v575)), 0_i64);
            let _ = ((l.v575.wrapping_add(84144_i64)), 1024_i64);
            let _ = ((l.v575.wrapping_add(84152_i64)), l.v676);
            let _ = ((l.v575.wrapping_add(84176_i64)), l.v748);
            let _ = ((0_i64.wrapping_add(l.v575)), (l.v747 as i64));
            let _ = ((0_i64.wrapping_add(l.v575)), 0_i64);
            let _ = ((l.v575.wrapping_add(84192_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(84200_i64)), l.v829);
            let _ = ((0_i64.wrapping_add(l.v575)), (l.v970 as i64));
            let _ = ((l.v575.wrapping_add(84224_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(l.v575)), 8_i64);
            let _ = ((l.v575.wrapping_add(84240_i64)), (l.v969 as i64));
            let _ = ((0_i64.wrapping_add(l.v575)), -1_i64);
            let _ = ((0_i64.wrapping_add(l.v575)), -1_i64);
            let _ = ((l.v575.wrapping_add(84336_i64)), -9223372036854775806_i64);
            let _ = ((l.v575.wrapping_add(84344_i64)), 1_i64);
            let _ = ((0_i64.wrapping_add(l.v575)), -1_i64);
            let _ = ((0_i64.wrapping_add(l.v575)), (l.v832 as i64));
            let _ = ((0_i64.wrapping_add(l.v575)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v575.wrapping_add(84384_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(84416_i64)), l.v717);
            let _ = ((0_i64.wrapping_add(l.v575)), (l.v716 as i64));
            let _ = ((l.v575.wrapping_add(84432_i64)), 0_i64);
            l.v608 = (l.v854 as i128);
            l.v609 = ((l.v854.wrapping_add(16_i64)) as i128);
            let _ = ((l.v575.wrapping_add(84464_i64)), (l.v854.wrapping_add(28_i64)));
            let _ = ((l.v575.wrapping_add(84452_i64)), (l.v609 as i64));
            let _ = ((l.v575.wrapping_add(84436_i64)), (l.v608 as i64));
            let _ = ((l.v575.wrapping_add(84480_i64)), (l.v687 as i64));
            let _ = ((l.v575.wrapping_add(84484_i64)), (l.v688 as i64));
            let _ = ((l.v575.wrapping_add(84485_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(l.v575)), 0_i64);
            let _ = ((l.v575.wrapping_add(83792_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(l.v575)), 8_i64);
            let _ = ((l.v575.wrapping_add(83808_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(l.v575)), 1_i64);
            let _ = ((l.v575.wrapping_add(83832_i64)), (l.v972 as i64));
            let _ = ((0_i64.wrapping_add(l.v575)), 8_i64);
            let _ = ((l.v575.wrapping_add(83856_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(83880_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v575.wrapping_add(83864_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(l.v575)), (l.v825 as i64));
            let _ = ((l.v575.wrapping_add(83904_i64)), l.v691);
            let _ = ((l.v575.wrapping_add(83912_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(l.v575)), (l.v971 as i64));
            let _ = ((l.v575.wrapping_add(83936_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(83976_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(83984_i64)), 1_i64);
            let _ = ((l.v575.wrapping_add(85184_i64)), l.v750);
            let _ = ((0_i64.wrapping_add(l.v575)), (l.v749 as i64));
            let _ = ((0_i64.wrapping_add(l.v575)), -4503599627370496_i64);
            let _ = ((l.v575.wrapping_add(82208_i64)), 256_i64);
            let _ = ((0_i64.wrapping_add(l.v575)), (l.v822 as i64));
            let _ = ((l.v575.wrapping_add(82224_i64)), (l.v798 as i64));
            let _ = ((0_i64.wrapping_add(l.v575)), 8_i64);
            let _ = ((l.v575.wrapping_add(82248_i64)), (l.v797 as i64));
            let _ = ((0_i64.wrapping_add(l.v575)), 8_i64);
            let _ = ((l.v575.wrapping_add(82272_i64)), (l.v714 as i64));
            let _ = ((0_i64.wrapping_add(l.v575)), 8_i64);
            let _ = ((l.v575.wrapping_add(82296_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(l.v575)), 8_i64);
            let _ = ((l.v575.wrapping_add(82320_i64)), (l.v713 as i64));
            let _ = ((0_i64.wrapping_add(l.v575)), 8_i64);
            let _ = ((l.v575.wrapping_add(82344_i64)), (l.v712 as i64));
            let _ = ((0_i64.wrapping_add(l.v575)), 8_i64);
            let _ = ((l.v575.wrapping_add(82368_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(82376_i64)), l.v821);
            let _ = ((0_i64.wrapping_add(l.v575)), (l.v710 as i64));
            let _ = ((l.v575.wrapping_add(82392_i64)), (l.v19 as i64));
            let _ = ((l.v575.wrapping_add(82400_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(l.v575)), 0_i64);
            let _ = ((0_i64.wrapping_add(l.v575)), -1_i64);
            let _ = ((0_i64.wrapping_add(l.v575)), 2_i64);
            let _ = ((l.v575.wrapping_add(83744_i64)), 0_i64);
            let _ = memcpy(&[(l.v575.wrapping_add(43712_i64)), l.v1506, 8832_i64]);
            let _ = ((0_i64.wrapping_add(l.v575)), 32_i64);
            let _ = ((l.v575.wrapping_add(84552_i64)), l.v823);
            let _ = ((l.v575.wrapping_add(84560_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(l.v575)), -1_i64);
            let _ = ((l.v575.wrapping_add(52544_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(52584_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(52600_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(52608_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(52616_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(52624_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(52640_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v575.wrapping_add(52656_i64)), (l.v577.wrapping_add(4_i64)));
            l.v610 = ((l.v818 as i64) as u64);
            let _ = ((l.v575.wrapping_add(52664_i64)), (l.v818 as i64));
            let _ = ((l.v575.wrapping_add(52672_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(52688_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v575.wrapping_add(52704_i64)), (l.v577.wrapping_add(5_i64)));
            let _ = ((l.v575.wrapping_add(52712_i64)), (l.v610 as i64));
            let _ = ((l.v575.wrapping_add(52736_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v575.wrapping_add(52720_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(52752_i64)), (l.v577.wrapping_add(6_i64)));
            let _ = ((l.v575.wrapping_add(52760_i64)), (l.v610 as i64));
            let _ = ((l.v575.wrapping_add(52768_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(52784_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v575.wrapping_add(52800_i64)), (l.v577.wrapping_add(7_i64)));
            let _ = ((l.v575.wrapping_add(52808_i64)), (l.v610 as i64));
            let _ = ((l.v575.wrapping_add(52816_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(52832_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v575.wrapping_add(52848_i64)), (l.v577.wrapping_add(1_i64)));
            let _ = ((l.v575.wrapping_add(52856_i64)), (l.v610 as i64));
            let _ = ((l.v575.wrapping_add(52880_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v575.wrapping_add(52864_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(52896_i64)), (l.v577.wrapping_add(9_i64)));
            let _ = ((l.v575.wrapping_add(52904_i64)), (l.v610 as i64));
            let _ = ((l.v575.wrapping_add(52928_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v575.wrapping_add(52912_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(52944_i64)), (l.v577.wrapping_add(10_i64)));
            let _ = ((l.v575.wrapping_add(52952_i64)), (l.v610 as i64));
            let _ = ((l.v575.wrapping_add(52960_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(52976_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v575.wrapping_add(52992_i64)), (l.v577.wrapping_add(11_i64)));
            let _ = ((l.v575.wrapping_add(53000_i64)), (l.v610 as i64));
            let _ = ((l.v575.wrapping_add(53008_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(53024_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v575.wrapping_add(53040_i64)), l.v708);
            let _ = ((l.v575.wrapping_add(53048_i64)), (l.v610 as i64));
            let _ = ((l.v575.wrapping_add(53056_i64)), l.v820);
            let _ = ((l.v575.wrapping_add(53064_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(53072_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(53088_i64)), 2_i64);
            let _ = ((l.v575.wrapping_add(53632_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(53640_i64)), 4_i64);
            let _ = ((l.v575.wrapping_add(53648_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(53664_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(53672_i64)), (l.v799 as i64));
            let _ = ((l.v575.wrapping_add(53688_i64)), 8_i64);
            let _ = ((l.v575.wrapping_add(53696_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(53704_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(53712_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(53720_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(53756_i64)), (l.v857.wrapping_add(32_i64)));
            l.v611 = (l.v857 as i128);
            let _ = ((l.v575.wrapping_add(53740_i64)), (l.v857.wrapping_add(16_i64)));
            let _ = ((l.v575.wrapping_add(53724_i64)), (l.v611 as i64));
            let _ = ((l.v575.wrapping_add(53760_i64)), l.v577);
            let _ = ((l.v575.wrapping_add(53768_i64)), (l.v610 as i64));
            let _ = ((l.v575.wrapping_add(53792_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v575.wrapping_add(53776_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(53808_i64)), l.v701);
            let _ = ((l.v575.wrapping_add(53816_i64)), (l.v610 as i64));
            let _ = ((l.v575.wrapping_add(53840_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v575.wrapping_add(53824_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(53856_i64)), l.v709);
            let _ = ((l.v575.wrapping_add(53864_i64)), (l.v610 as i64));
            let _ = ((l.v575.wrapping_add(53888_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v575.wrapping_add(53872_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(53904_i64)), l.v683);
            let _ = ((l.v575.wrapping_add(53912_i64)), (l.v610 as i64));
            let _ = ((l.v575.wrapping_add(53936_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v575.wrapping_add(53920_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(53952_i64)), l.v661);
            l.v612 = ((l.v819 as i64) as u64);
            let _ = ((l.v575.wrapping_add(53960_i64)), (l.v819 as i64));
            let _ = ((l.v575.wrapping_add(53981_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(53968_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(53997_i64)), 2_i64);
            let _ = ((0_i64.wrapping_add(l.v575)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v575.wrapping_add(83664_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(83696_i64)), l.v692);
            let _ = ((0_i64.wrapping_add(l.v575)), (l.v612 as i64));
            let _ = ((l.v575.wrapping_add(83712_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(83720_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(83740_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(82416_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(82424_i64)), 4_i64);
            let _ = ((0_i64.wrapping_add(l.v575)), 0_i64);
            let _ = ((l.v575.wrapping_add(82440_i64)), -1_i64);
            let _ = ((l.v575.wrapping_add(82536_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(85273_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(l.v575)), 2_i64);
            let _ = ((l.v575.wrapping_add(84008_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(84024_i64)), 8192_i64);
            let _ = ((0_i64.wrapping_add(l.v575)), 0_i64);
            let _ = ((l.v575.wrapping_add(84056_i64)), 0_i64);
            let _ = memcpy(&[(l.v575.wrapping_add(83376_i64)), l.v1097, 176_i64]);
            let _ = ((l.v575.wrapping_add(54000_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(l.v575)), 0_i64);
            let _ = ((l.v575.wrapping_add(85208_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(84576_i64)), 1_i64);
            let _ = ((l.v575.wrapping_add(84584_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(8_i64)), 0_i64);
            let _ = (l.v575, 0_i64);
            let _ = ((l.v575.wrapping_add(85088_i64)), -1_i64);
            let _ = ((l.v575.wrapping_add(85112_i64)), -1_i64);
            let _ = ((l.v575.wrapping_add(85256_i64)), 4575657222473777152_i64);
            let _ = ((0_i64.wrapping_add(l.v575)), 1065353216_i64);
            let _ = ((l.v575.wrapping_add(85224_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(85268_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(83760_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(85136_i64)), -1_i64);
            let _ = ((l.v575.wrapping_add(83552_i64)), -1_i64);
            let _ = ((l.v575.wrapping_add(85160_i64)), l.v816);
            let _ = ((0_i64.wrapping_add(l.v575)), (l.v842 as i64));
            let _ = ((l.v575.wrapping_add(84608_i64)), (l.v843 as i64));
            let _ = ((0_i64.wrapping_add(l.v575)), 0_i64);
            let _ = ((l.v575.wrapping_add(54016_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(54032_i64)), (l.v715 as i64));
            let _ = memcpy(&[(l.v575.wrapping_add(54040_i64)), l.v977, 272_i64]);
            let _ = ((l.v575.wrapping_add(54312_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(54328_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(54344_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(54360_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(54392_i64)), 0_i64);
            l.v613 = ((l.v735 as i64) as i128);
            l.v614 = ((l.v736 as i64) as i128);
            l.v615 = ((l.v737 as i64) as i128);
            let _ = ((l.v575.wrapping_add(54408_i64)), (l.v734 as i64));
            let _ = ((l.v575.wrapping_add(54424_i64)), (l.v613 as i64));
            let _ = ((l.v575.wrapping_add(54440_i64)), (l.v614 as i64));
            let _ = ((l.v575.wrapping_add(54456_i64)), (l.v615 as i64));
            let _ = ((l.v575.wrapping_add(54472_i64)), (l.v738 as i64));
            let _ = ((l.v575.wrapping_add(54488_i64)), l.v739);
            let _ = ((l.v575.wrapping_add(54496_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(54512_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(54528_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(54544_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(54560_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(54592_i64)), l.v794);
            let _ = ((l.v575.wrapping_add(54576_i64)), (l.v793 as i64));
            let _ = ((l.v575.wrapping_add(54600_i64)), (l.v791 as i64));
            let _ = ((l.v575.wrapping_add(54616_i64)), l.v792);
            let _ = ((l.v575.wrapping_add(54624_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(54640_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(54656_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(54672_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(54688_i64)), (l.v789 as i64));
            let _ = ((l.v575.wrapping_add(54704_i64)), l.v790);
            let _ = ((l.v575.wrapping_add(54712_i64)), (l.v787 as i64));
            let _ = ((l.v575.wrapping_add(54728_i64)), l.v788);
            let _ = ((l.v575.wrapping_add(54736_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(54752_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(54768_i64)), 0_i64);
            let _ = memcpy(&[(l.v575.wrapping_add(54784_i64)), (l.v973 as i64), 448_i64]);
            let _ = ((l.v575.wrapping_add(55232_i64)), 2_i64);
            let _ = ((l.v575.wrapping_add(55360_i64)), (l.v732 as i64));
            let _ = ((l.v575.wrapping_add(55344_i64)), (l.v731 as i64));
            let _ = ((l.v575.wrapping_add(55328_i64)), (l.v730 as i64));
            let _ = ((l.v575.wrapping_add(55312_i64)), (l.v729 as i64));
            l.v616 = (l.v727 as i128);
            l.v617 = ((l.v727.wrapping_add(2_i64)) as i128);
            l.v618 = ((l.v727.wrapping_add(4_i64)) as i128);
            let _ = ((l.v575.wrapping_add(55296_i64)), (l.v728 as i64));
            let _ = ((l.v575.wrapping_add(55280_i64)), (l.v618 as i64));
            let _ = ((l.v575.wrapping_add(55264_i64)), (l.v617 as i64));
            let _ = ((l.v575.wrapping_add(55248_i64)), (l.v616 as i64));
            let _ = ((l.v575.wrapping_add(55392_i64)), l.v786);
            let _ = ((l.v575.wrapping_add(55376_i64)), (l.v785 as i64));
            let _ = ((l.v575.wrapping_add(55416_i64)), l.v784);
            let _ = ((l.v575.wrapping_add(55400_i64)), (l.v783 as i64));
            let _ = ((l.v575.wrapping_add(55440_i64)), l.v782);
            let _ = ((l.v575.wrapping_add(55424_i64)), (l.v781 as i64));
            let _ = ((l.v575.wrapping_add(55464_i64)), l.v780);
            let _ = ((l.v575.wrapping_add(55448_i64)), (l.v779 as i64));
            let _ = ((l.v575.wrapping_add(55488_i64)), l.v778);
            let _ = ((l.v575.wrapping_add(55472_i64)), (l.v777 as i64));
            let _ = ((l.v575.wrapping_add(55592_i64)), l.v744);
            let _ = ((l.v575.wrapping_add(55576_i64)), (l.v743 as i64));
            let _ = ((l.v575.wrapping_add(55560_i64)), (l.v742 as i64));
            l.v619 = (0_i64 as i128);
            l.v620 = ((0_i64.wrapping_add(2_i64)) as i128);
            l.v621 = (0_i64 as i128);
            let _ = ((l.v575.wrapping_add(55544_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v575.wrapping_add(55528_i64)), (l.v621 as i64));
            let _ = ((l.v575.wrapping_add(55512_i64)), (l.v620 as i64));
            let _ = ((l.v575.wrapping_add(55496_i64)), (l.v619 as i64));
            let _ = ((l.v575.wrapping_add(55616_i64)), l.v776);
            let _ = ((l.v575.wrapping_add(55600_i64)), (l.v775 as i64));
            l.v622 = ((l.v773 as i64) as i128);
            let _ = ((l.v575.wrapping_add(55640_i64)), (l.v774 as i64));
            let _ = ((l.v575.wrapping_add(55624_i64)), (l.v622 as i64));
            let _ = ((l.v575.wrapping_add(55704_i64)), (l.v852.wrapping_add(6_i64)));
            l.v623 = (l.v852 as i128);
            l.v624 = ((l.v852.wrapping_add(2_i64)) as i128);
            let _ = ((l.v575.wrapping_add(55688_i64)), (l.v852.wrapping_add(4_i64)));
            let _ = ((l.v575.wrapping_add(55672_i64)), (l.v624 as i64));
            let _ = ((l.v575.wrapping_add(55656_i64)), (l.v623 as i64));
            l.v625 = ((l.v858 as i64) as i128);
            l.v626 = ((l.v859 as i64) as i128);
            l.v627 = ((l.v860 as i64) as i128);
            let _ = ((l.v575.wrapping_add(55760_i64)), (l.v861 as i64));
            let _ = ((l.v575.wrapping_add(55744_i64)), (l.v627 as i64));
            let _ = ((l.v575.wrapping_add(55728_i64)), (l.v626 as i64));
            let _ = ((l.v575.wrapping_add(55712_i64)), (l.v625 as i64));
            l.v628 = (l.v867 as i128);
            l.v629 = ((l.v867.wrapping_add(2_i64)) as i128);
            l.v630 = ((l.v867.wrapping_add(4_i64)) as i128);
            let _ = ((l.v575.wrapping_add(55824_i64)), (l.v868 as i64));
            let _ = ((l.v575.wrapping_add(55808_i64)), (l.v630 as i64));
            let _ = ((l.v575.wrapping_add(55792_i64)), (l.v629 as i64));
            let _ = ((l.v575.wrapping_add(55776_i64)), (l.v628 as i64));
            let _ = ((l.v575.wrapping_add(55856_i64)), l.v772);
            let _ = ((l.v575.wrapping_add(55840_i64)), (l.v771 as i64));
            let _ = ((l.v575.wrapping_add(55880_i64)), l.v770);
            let _ = ((l.v575.wrapping_add(55864_i64)), (l.v769 as i64));
            let _ = ((l.v575.wrapping_add(55904_i64)), l.v768);
            let _ = ((l.v575.wrapping_add(55888_i64)), (l.v767 as i64));
            let _ = ((l.v575.wrapping_add(55928_i64)), l.v766);
            let _ = ((l.v575.wrapping_add(55912_i64)), (l.v765 as i64));
            let _ = ((l.v575.wrapping_add(55952_i64)), l.v764);
            let _ = ((l.v575.wrapping_add(55936_i64)), (l.v763 as i64));
            let _ = memcpy(&[(l.v575.wrapping_add(55960_i64)), l.v869, 160_i64]);
            let _ = ((l.v575.wrapping_add(56136_i64)), l.v762);
            let _ = ((l.v575.wrapping_add(56120_i64)), (l.v761 as i64));
            let _ = ((l.v575.wrapping_add(56160_i64)), l.v760);
            let _ = ((l.v575.wrapping_add(56144_i64)), (l.v759 as i64));
            let _ = ((l.v575.wrapping_add(56200_i64)), l.v758);
            let _ = ((l.v575.wrapping_add(56168_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(56208_i64)), (l.v755 as i64));
            let _ = ((l.v575.wrapping_add(56224_i64)), l.v756);
            let _ = memcpy(&[(l.v575.wrapping_add(56232_i64)), l.v887, 176_i64]);
            let _ = ((l.v575.wrapping_add(56408_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(56424_i64)), 2_i64);
            let _ = ((l.v575.wrapping_add(56456_i64)), (l.v866.wrapping_add(31_i64)));
            l.v631 = (l.v866 as i128);
            let _ = ((l.v575.wrapping_add(56441_i64)), (l.v866.wrapping_add(16_i64)));
            let _ = ((l.v575.wrapping_add(56425_i64)), (l.v631 as i64));
            l.v632 = ((l.v754 as i64) as i128);
            let _ = ((l.v575.wrapping_add(56464_i64)), (l.v753 as i64));
            let _ = ((l.v575.wrapping_add(56480_i64)), (l.v632 as i64));
            l.v633 = ((l.v845 as i64) as i128);
            l.v634 = ((l.v846 as i64) as i128);
            l.v635 = ((l.v847 as i64) as i128);
            let _ = ((l.v575.wrapping_add(56496_i64)), (l.v844 as i64));
            let _ = ((l.v575.wrapping_add(56512_i64)), (l.v633 as i64));
            let _ = ((l.v575.wrapping_add(56528_i64)), (l.v634 as i64));
            let _ = ((l.v575.wrapping_add(56544_i64)), (l.v635 as i64));
            let _ = ((l.v575.wrapping_add(56560_i64)), (l.v848 as i64));
            let _ = ((l.v575.wrapping_add(56576_i64)), (l.v849 as i64));
            let _ = ((l.v575.wrapping_add(56592_i64)), (l.v850 as i64));
            let _ = ((l.v575.wrapping_add(56608_i64)), (l.v851 as i64));
            let _ = memcpy(&[(l.v575.wrapping_add(56624_i64)), (l.v1098 as i64), 408_i64]);
            let _ = ((l.v575.wrapping_add(57032_i64)), ((l.v663 as i64).wrapping_add(0_i64)));
            let _ = qmemcpy(&[(l.v575.wrapping_add(57040_i64)), l.v853, 48_i64]);
            l.v636 = (0_i64 as i128);
            l.v637 = ((0_i64.wrapping_add(2_i64)) as i128);
            let _ = ((l.v575.wrapping_add(57120_i64)), (l.v865 as i64));
            let _ = ((l.v575.wrapping_add(57104_i64)), (l.v637 as i64));
            let _ = ((l.v575.wrapping_add(57088_i64)), (l.v636 as i64));
            let _ = ((l.v575.wrapping_add(57136_i64)), l.v815);
            l.v638 = ((0_i64.wrapping_add(2_i64)) as i128);
            let _ = ((l.v575.wrapping_add(57144_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(57176_i64)), l.v856);
            let _ = ((l.v575.wrapping_add(57160_i64)), (l.v638 as i64));
            let _ = ((l.v575.wrapping_add(57184_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(57192_i64)), (l.v908 as i64));
            let _ = ((l.v575.wrapping_add(57208_i64)), l.v814);
            let _ = ((l.v575.wrapping_add(57216_i64)), l.v813);
            let _ = ((l.v575.wrapping_add(57224_i64)), (l.v906 as i64));
            let _ = ((l.v575.wrapping_add(57240_i64)), l.v812);
            let _ = ((l.v575.wrapping_add(57248_i64)), (l.v905 as i64));
            let _ = ((l.v575.wrapping_add(57264_i64)), l.v811);
            let _ = ((l.v575.wrapping_add(57272_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(57288_i64)), l.v810);
            let _ = ((l.v575.wrapping_add(57296_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(57312_i64)), l.v809);
            let _ = ((l.v575.wrapping_add(57320_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(57352_i64)), l.v752);
            let _ = ((l.v575.wrapping_add(57336_i64)), (l.v751 as i64));
            let _ = ((l.v575.wrapping_add(57360_i64)), 4629137466983448576_i64);
            let _ = qmemcpy(&[(l.v575.wrapping_add(57368_i64)), l.v733, 28_i64]);
            let _ = ((l.v575.wrapping_add(57396_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(57402_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(57410_i64)), (l.v907 as i64));
            let _ = ((l.v575.wrapping_add(57414_i64)), (l.v559 as i64));
            let _ = ((l.v575.wrapping_add(57419_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(57415_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(57421_i64)), (l.v904 as i64));
            let _ = ((l.v575.wrapping_add(57431_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(57425_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(79392_i64)), -2_i64);
            let _ = ((0_i64.wrapping_add(l.v575)), -2_i64);
            let _ = ((l.v575.wrapping_add(82200_i64)), l.v806);
            let _ = ((l.v575.wrapping_add(82544_i64)), 0_i64);
            l.v639 = ((l.v796 as i64) as i128);
            let _ = ((l.v575.wrapping_add(82560_i64)), (l.v795 as i64));
            let _ = ((0_i64.wrapping_add(l.v575)), (l.v639 as i64));
            let _ = ((0_i64.wrapping_add(l.v575)), 0_i64);
            let _ = ((0_i64.wrapping_add(l.v575)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v575.wrapping_add(82608_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(82640_i64)), l.v664);
            l.v640 = ((l.v807 as i64) as u64);
            let _ = ((0_i64.wrapping_add(l.v575)), (l.v807 as i64));
            let _ = ((0_i64.wrapping_add(l.v575)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v575.wrapping_add(82656_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(82688_i64)), l.v682);
            let _ = ((0_i64.wrapping_add(l.v575)), (l.v640 as i64));
            let _ = ((0_i64.wrapping_add(l.v575)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v575.wrapping_add(82704_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(82736_i64)), l.v677);
            let _ = ((0_i64.wrapping_add(l.v575)), (l.v640 as i64));
            let _ = ((0_i64.wrapping_add(l.v575)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v575.wrapping_add(82752_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(82784_i64)), l.v678);
            let _ = ((0_i64.wrapping_add(l.v575)), (l.v640 as i64));
            let _ = ((l.v575.wrapping_add(82800_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(l.v575)), 0_i64);
            l.v641 = (0_i64 as i128);
            let _ = ((l.v575.wrapping_add(82848_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v575.wrapping_add(82832_i64)), (l.v641 as i64));
            let _ = ((0_i64.wrapping_add(l.v575)), 0_i64);
            let _ = ((l.v575.wrapping_add(82880_i64)), l.v808);
            let _ = ((0_i64.wrapping_add(l.v575)), (l.v805 as i64));
            let _ = ((l.v575.wrapping_add(82896_i64)), l.v684);
            let _ = ((l.v575.wrapping_add(82904_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(l.v575)), 8_i64);
            let _ = ((l.v575.wrapping_add(82920_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(l.v575)), 8_i64);
            let _ = ((l.v575.wrapping_add(82944_i64)), (l.v804 as i64));
            let _ = ((0_i64.wrapping_add(l.v575)), 4_i64);
            let _ = ((l.v575.wrapping_add(82968_i64)), (l.v803 as i64));
            let _ = ((0_i64.wrapping_add(l.v575)), 8_i64);
            let _ = ((l.v575.wrapping_add(82992_i64)), (l.v802 as i64));
            let _ = ((0_i64.wrapping_add(l.v575)), 8_i64);
            let _ = ((l.v575.wrapping_add(83016_i64)), (l.v801 as i64));
            let _ = ((0_i64.wrapping_add(l.v575)), 8_i64);
            let _ = ((l.v575.wrapping_add(83040_i64)), (l.v800 as i64));
            let _ = ((0_i64.wrapping_add(l.v575)), 8_i64);
            let _ = ((l.v575.wrapping_add(83064_i64)), 0_i64);
            let _ = ((l.v575.wrapping_add(83088_i64)), l.v726);
            let _ = ((l.v575.wrapping_add(83072_i64)), (l.v725 as i64));
            let _ = ((l.v575.wrapping_add(83096_i64)), 1099511627776_i64);
            l._ret = sub_5d8d40(&[l.v979]);
            return None;
        }
        1614 => {
            return Some(1615);
        }
        1615 => {
            return Some(1616);
        }
        1616 => {
            return Some(1617);
        }
        1617 => {
            return Some(1618);
        }
        1618 => {
            return Some(1619);
        }
        1619 => {
            let _ = sub_16c986(&[8_i64, 48_i64]);
            return Some(1620);
        }
        1620 => {
            return Some(1621);
        }
        1621 => {
            let _ = sub_16c986(&[8_i64, 72_i64]);
            return Some(1622);
        }
        1622 => {
            return Some(1623);
        }
        1623 => {
            return Some(1624);
        }
        1624 => {
            let _ = sub_16c973(&[4_i64, 28_i64]);
            return Some(1625);
        }
        1625 => {
            let _ = sub_16c973(&[1_i64, l.v718]);
            return Some(1626);
        }
        1626 => {
            let _ = sub_16c973(&[8_i64, 0_i64]);
            return Some(1882);
        }
        1627 => {
            return Some(1628);
        }
        1628 => {
            l.v20 = (0_i64.wrapping_add(1_i64));
            l.v21 = (0_i64 as u64);
            return Some(1629);
        }
        1629 => {
            return Some(1630);
        }
        1630 => {
            return Some(if (__OFSUB__(&[((_InterlockedDecrement(&[0_i64]) & 3221225471_i64).wrapping_neg()), 1_i64]) != 0_i64) { 1631 } else { 1636 });
        }
        1631 => {
            let _ = sub_224bc0(&[0_i64]);
            return Some(if ((l.v21 as i64) == -1_i64) { 1632 } else { 1634 });
        }
        1632 => {
            return Some(1640);
        }
        1633 => {
            return Some(1634);
        }
        1634 => {
            return Some(1635);
        }
        1635 => {
            let _ = ((l.v842 as i64), (l.v21 as i64));
            let _ = (((l.v842 as i64).wrapping_add(1_i64)), l.v20);
            l.v843 = ((l.v21 as i64) as u64);
            return Some(1653);
        }
        1636 => {
            return Some(if ((l.v21 as i64) != -1_i64) { 1637 } else { 1639 });
        }
        1637 => {
            return Some(1635);
        }
        1638 => {
            return Some(1639);
        }
        1639 => {
            return Some(1640);
        }
        _ => None,
    }
}

// split-helper 42/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=1640..1680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part41(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f3650 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70a60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1640 => {
            l.v374 = (l.v372.wrapping_add(608_i64));
            l.v375 = ((l.v372.wrapping_add(616_i64)) as u64);
            l.v376 = 0_i64;
            l.v377 = ((l.v375 as i64) as u64);
            return Some(1641);
        }
        1641 => {
            l.v378 = ({ let _ = 47_i64; ({ let _ = l.v374; (l.v377 as i64) }) });
            l.v377 = ((l.v380 as i64) as u64);
            l.v381 = 1_i64;
            return Some(if (l.v378 != 1_i64) { 1642 } else { 1644 });
        }
        1642 => {
            return Some(1650);
        }
        1643 => {
            return Some(1644);
        }
        1644 => {
            return Some(if ((l.v374.wrapping_add((l.v377 as i64))) == 47_i64) { 1645 } else { 1649 });
        }
        1645 => {
            return Some(if (((l.v377 as i64) >= (l.v375 as i64)) || (({ let _ = 0_i64; ((l.v377 as i64) < (l.v375 as i64)) }) && ((l.v374.wrapping_add((l.v377 as i64))) < -64_i64))) { 1646 } else { 1647 });
        }
        1646 => {
            let _ = sub_1726a0(&[l.v374, (l.v375 as i64), 0_i64, (l.v377 as i64), 0_i64, (l.v379 as i64)]);
            return Some(1647);
        }
        1647 => {
            l.v376 = l.v374;
            l.v381 = (l.v377 as i64);
            return Some(1650);
        }
        1648 => {
            return Some(1649);
        }
        1649 => {
            return Some(if ((l.v377 as i64) <= (l.v375 as i64)) { 1641 } else { 1650 });
        }
        1650 => {
            let _ = (((l.v978 as i64).wrapping_add(0_i64)), l.v376);
            let _ = (((l.v978 as i64).wrapping_add(1_i64)), l.v381);
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v664.wrapping_add(504_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v664.wrapping_add(528_i64)));
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = sub_30d440(&[l.v1506, 0_i64, 0_i64]);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v1506);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v978 as i64));
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = sub_30d440(&[(l.v842 as i64), 0_i64, 0_i64]);
            return Some(if (l.v1506 != 0_i64) { 1651 } else { 1652 });
        }
        1651 => {
            let _ = free(&[(l.v1506.wrapping_add(8_i64))]);
            return Some(1652);
        }
        1652 => {
            return Some(1653);
        }
        1653 => {
            let _ = sub_b70a60(&[0_i64, 0_i64, 15_i64]);
            l.v383 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 1654 } else { 1656 });
        }
        1654 => {
            return Some(1724);
        }
        1655 => {
            return Some(1656);
        }
        1656 => {
            l.v384 = (0_i64.wrapping_add(1_i64));
            let _ = (0_i64, (0_i64.wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            l.v1107 = (0_i64 as i128);
            let _ = sub_5f3650(&[l.v1506, 0_i64]);
            return Some(if ((l.v1506.wrapping_add(0_i64)) == 255_i64) { 1657 } else { 1669 });
        }
        1657 => {
            l.v395 = (l.v1506.wrapping_add(8_i64));
            return Some(if ((l.v1506.wrapping_add(8_i64)) == 1_i64) { 1658 } else { 1662 });
        }
        1658 => {
            l.v407 = (((l.v1506.wrapping_add(8_i64)).wrapping_add(8_i64)) & 3_i64);
            return Some(if (((l.v407.wrapping_sub(2_i64)) < 2_i64) || (l.v407 == 0_i64)) { 1659 } else { 1661 });
        }
        1659 => {
            return Some(1667);
        }
        1660 => {
            return Some(1661);
        }
        1661 => {
            l.v396 = (l.v1506.wrapping_add(8_i64));
            let _ = (((l.v1506.wrapping_add(8_i64)).wrapping_add(8_i64)).wrapping_sub(1_i64));
            return Some(1666);
        }
        1662 => {
            return Some(if (((l.v1506.wrapping_add(8_i64)) != 0_i64) || (((l.v1506.wrapping_add(8_i64)).wrapping_add(16_i64)) == 0_i64)) { 1663 } else { 1665 });
        }
        1663 => {
            return Some(1667);
        }
        1664 => {
            return Some(1665);
        }
        1665 => {
            l.v396 = (l.v1506.wrapping_add(8_i64));
            let _ = free(&[((l.v1506.wrapping_add(8_i64)).wrapping_add(8_i64))]);
            return Some(1666);
        }
        1666 => {
            l.v395 = l.v396;
            return Some(1667);
        }
        1667 => {
            let _ = free(&[l.v395]);
            let _ = (((l.v1104 as i64).wrapping_add(0_i64)), -1_i64);
            return Some(1713);
        }
        1668 => {
            return Some(1669);
        }
        1669 => {
            let _ = (l.v979, (l.v1506.wrapping_add(16_i64)));
            l.v978 = (l.v1506 as i128);
            return Some(if ((l.v1506.wrapping_add(0_i64)) != 5_i64) { 1670 } else { 1672 });
        }
        1670 => {
            return Some(1712);
        }
        1671 => {
            return Some(1672);
        }
        1672 => {
            let _ = ((l.v671 as i64), ((l.v978 as i64).wrapping_add(1_i64)));
            return Some(if (((l.v978 as i64).wrapping_add(1_i64)) == 0_i64) { 1673 } else { 1675 });
        }
        1673 => {
            return Some(1712);
        }
        1674 => {
            return Some(1675);
        }
        1675 => {
            let _ = ((l.v666 as i64), l.v383);
            l.v661 = l.v384;
            l.v385 = (l.v979.wrapping_add(0_i64));
            l.v667 = (l.v979.wrapping_add(0_i64));
            l.v386 = (l.v671 as i64);
            return Some(1676);
        }
        1676 => {
            l.v387 = (l.v386.wrapping_add(360_i64));
            let _ = (((l.v663 as i64).wrapping_add(0_i64)), l.v386);
            l.v662 = ((l.v386.wrapping_add(626_i64)) as u64);
            l.v388 = (3_i64.wrapping_mul((8_i64.wrapping_mul((l.v662 as i64)))));
            l.v389 = (-1_i64 as u64);
            return Some(1677);
        }
        1677 => {
            return Some(if (l.v388 == 0_i64) { 1678 } else { 1684 });
        }
        1678 => {
            l.v389 = ((l.v662 as i64) as u64);
            l.v384 = l.v661;
            l.v383 = (l.v666 as i64);
            return Some(1679);
        }
        1679 => {
            l.v224 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v224 as i64) != 0_i64) { 1680 } else { 1682 });
        }
        _ => None,
    }
}

// split-helper 43/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=1680..1720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part42(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1680 => {
            return Some(1712);
        }
        1681 => {
            return Some(1682);
        }
        1682 => {
            l.v386 = (((l.v663 as i64).wrapping_add(0_i64)).wrapping_add(((8_i64.wrapping_mul((l.v389 as i64))).wrapping_add(632_i64))));
            return Some(1676);
        }
        1683 => {
            return Some(1684);
        }
        1684 => {
            l.v390 = (l.v387.wrapping_add(24_i64));
            l.v391 = (l.v387.wrapping_add(16_i64));
            l.v392 = (memcmp(&[0_i64, (l.v387.wrapping_add(8_i64)), (if (l.v391 != 0_i64) { 1_i64 } else { 0_i64 })]) as i32);
            l.v393 = (1_i64.wrapping_sub(l.v391));
            return Some(if ((l.v392 as i64) != 0_i64) { 1685 } else { 1686 });
        }
        1685 => {
            l.v393 = (l.v392 as i64);
            return Some(1686);
        }
        1686 => {
            l.v394 = (((if (l.v393 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v393 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v389 = (l.v389 as i64).wrapping_add(1_i64) as u64;
            l.v388 = (l.v388 as i64).wrapping_sub(24_i64);
            l.v387 = l.v390;
            return Some(if ((l.v394 as i64) == 1_i64) { 1677 } else { 1687 });
        }
        1687 => {
            l.v384 = l.v661;
            l.v383 = (l.v666 as i64);
            return Some(if ((l.v394 as i64) != 0_i64) { 1688 } else { 1690 });
        }
        1688 => {
            return Some(1679);
        }
        1689 => {
            return Some(1690);
        }
        1690 => {
            l.v397 = (32_i64.wrapping_mul((l.v389 as i64)));
            return Some(if (((((l.v663 as i64).wrapping_add(0_i64)).wrapping_add(l.v397)) != 3_i64) || (((l.v397.wrapping_add((((l.v663 as i64).wrapping_add(0_i64)).wrapping_add(24_i64)))) != 7_i64) || (bcmp(&[(l.v397.wrapping_add((((l.v663 as i64).wrapping_add(0_i64)).wrapping_add(16_i64)))), 0_i64, 7_i64]) != 0_i64))) { 1691 } else { 1693 });
        }
        1691 => {
            return Some(1712);
        }
        1692 => {
            return Some(1693);
        }
        1693 => {
            return Some(1694);
        }
        1694 => {
            l.v398 = ((l.v671 as i64).wrapping_add(360_i64));
            let _ = (((l.v663 as i64).wrapping_add(0_i64)), ((l.v671 as i64).wrapping_add(626_i64)));
            l.v399 = (3_i64.wrapping_mul((8_i64.wrapping_mul(((l.v663 as i64).wrapping_add(0_i64))))));
            l.v400 = -1_i64;
            return Some(1695);
        }
        1695 => {
            return Some(if (l.v399 == 0_i64) { 1696 } else { 1702 });
        }
        1696 => {
            l.v400 = ((l.v663 as i64).wrapping_add(0_i64));
            return Some(1697);
        }
        1697 => {
            l.v224 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v384 = l.v661;
            l.v383 = (l.v666 as i64);
            return Some(if ((l.v224 as i64) != 0_i64) { 1698 } else { 1700 });
        }
        1698 => {
            return Some(1712);
        }
        1699 => {
            return Some(1700);
        }
        1700 => {
            let _ = ((l.v671 as i64), ((l.v671 as i64).wrapping_add(((8_i64.wrapping_mul(l.v400)).wrapping_add(632_i64)))));
            return Some(1694);
        }
        1701 => {
            return Some(1702);
        }
        1702 => {
            l.v401 = (l.v398.wrapping_add(24_i64));
            l.v402 = ((l.v398.wrapping_add(16_i64)) as u64);
            l.v403 = (((l.v402 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v402 as i64) >= 4_i64) { 1703 } else { 1704 });
        }
        1703 => {
            l.v402 = (4_i64 as u64);
            return Some(1704);
        }
        1704 => {
            l.v404 = ((l.v403 as i64).wrapping_neg());
            l.v405 = (memcmp(&[0_i64, (l.v398.wrapping_add(8_i64)), (l.v402 as i64)]) as i32);
            return Some(if ((l.v405 as i64) != 0_i64) { 1705 } else { 1706 });
        }
        1705 => {
            l.v404 = (l.v405 as i64);
            return Some(1706);
        }
        1706 => {
            l.v406 = (((if (l.v404 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v404 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v400 = (l.v400 as i64).wrapping_add(1_i64) as i64;
            l.v399 = (l.v399 as i64).wrapping_sub(24_i64);
            l.v398 = l.v401;
            return Some(if ((l.v406 as i64) == 1_i64) { 1695 } else { 1707 });
        }
        1707 => {
            return Some(if ((l.v406 as i64) != 0_i64) { 1708 } else { 1710 });
        }
        1708 => {
            return Some(1697);
        }
        1709 => {
            return Some(1710);
        }
        1710 => {
            l.v408 = (32_i64.wrapping_mul(l.v400));
            l.v384 = l.v661;
            l.v383 = (l.v666 as i64);
            return Some(if (((l.v671 as i64).wrapping_add(l.v408)) != 4_i64) { 1711 } else { 1718 });
        }
        1711 => {
            return Some(1712);
        }
        1712 => {
            let _ = (((l.v1104 as i64).wrapping_add(0_i64)), -1_i64);
            let _ = sub_5946b0(&[(l.v978 as i64)]);
            return Some(1713);
        }
        1713 => {
            return Some(if (l.v383 == 0_i64) { 1714 } else { 1716 });
        }
        1714 => {
            return Some(1722);
        }
        1715 => {
            return Some(1716);
        }
        1716 => {
            return Some(1720);
        }
        1717 => {
            return Some(1718);
        }
        1718 => {
            let _ = ({ let _ = (l.v1104 as i64); ({ let _ = (l.v408.wrapping_add(((l.v671 as i64).wrapping_add(16_i64)))); ((l.v408.wrapping_add(((l.v671 as i64).wrapping_add(16_i64)))).wrapping_add((32_i64.wrapping_mul((l.v408.wrapping_add(((l.v671 as i64).wrapping_add(24_i64)))))))) }) });
            let _ = sub_5946b0(&[(l.v978 as i64)]);
            return Some(if ((l.v666 as i64) != 0_i64) { 1719 } else { 1721 });
        }
        1719 => {
            return Some(1720);
        }
        _ => None,
    }
}

// split-helper 44/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=1720..1760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part43(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1946e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_194730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1949a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1720 => {
            let _ = free(&[l.v384]);
            return Some(1721);
        }
        1721 => {
            return Some(1722);
        }
        1722 => {
            return Some(if (((l.v1104 as i64).wrapping_add(0_i64)) == -1_i64) { 1723 } else { 1771 });
        }
        1723 => {
            return Some(1724);
        }
        1724 => {
            l.v482 = malloc(&[168_i64]);
            return Some(if (l.v482 == 0_i64) { 1725 } else { 1727 });
        }
        1725 => {
            return Some(2024);
        }
        1726 => {
            return Some(1727);
        }
        1727 => {
            l.v483 = l.v482;
            return Some(if (0_i64 != 2_i64) { 1728 } else { 1729 });
        }
        1728 => {
            let _ = sub_1946e0(&[]);
            return Some(1729);
        }
        1729 => {
            return Some(if (((0_i64 & 8_i64) != 0_i64) || ((0_i64 >= -16_i64) || (({ l.v488 = 0_i64; (l.v488 as i64) }) != _InterlockedCompareExchange64(&[0_i64, (0_i64.wrapping_add(16_i64)), 0_i64])))) { 1730 } else { 1731 });
        }
        1730 => {
            let _ = sub_1949a0(&[]);
            return Some(1731);
        }
        1731 => {
            let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 28_i64; 0_i64 }) }) }) });
            return Some(if ((_InterlockedExchangeAdd64(&[0_i64, -16_i64]) & -14_i64) == 18_i64) { 1732 } else { 1733 });
        }
        1732 => {
            let _ = sub_194730(&[]);
            return Some(1733);
        }
        1733 => {
            let _ = ((l.v483.wrapping_add(2_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (l.v483, 0_i64);
            return Some(if (0_i64 != 2_i64) { 1734 } else { 1735 });
        }
        1734 => {
            let _ = sub_1946e0(&[]);
            return Some(1735);
        }
        1735 => {
            return Some(if (((0_i64 & 8_i64) != 0_i64) || ((0_i64 >= -16_i64) || (({ l.v489 = 0_i64; (l.v489 as i64) }) != _InterlockedCompareExchange64(&[0_i64, (0_i64.wrapping_add(16_i64)), 0_i64])))) { 1736 } else { 1737 });
        }
        1736 => {
            let _ = sub_1949a0(&[]);
            return Some(1737);
        }
        1737 => {
            let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 30_i64; 0_i64 }) }) }) });
            return Some(if ((_InterlockedExchangeAdd64(&[0_i64, -16_i64]) & -14_i64) == 18_i64) { 1738 } else { 1739 });
        }
        1738 => {
            let _ = sub_194730(&[]);
            return Some(1739);
        }
        1739 => {
            let _ = ((l.v483.wrapping_add(5_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v483.wrapping_add(24_i64)), 0_i64);
            return Some(if (0_i64 != 2_i64) { 1740 } else { 1741 });
        }
        1740 => {
            let _ = sub_1946e0(&[]);
            return Some(1741);
        }
        1741 => {
            return Some(if (((0_i64 & 8_i64) != 0_i64) || ((0_i64 >= -16_i64) || (({ l.v490 = 0_i64; (l.v490 as i64) }) != _InterlockedCompareExchange64(&[0_i64, (0_i64.wrapping_add(16_i64)), 0_i64])))) { 1742 } else { 1743 });
        }
        1742 => {
            let _ = sub_1949a0(&[]);
            return Some(1743);
        }
        1743 => {
            let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 27_i64; 0_i64 }) }) }) });
            return Some(if ((_InterlockedExchangeAdd64(&[0_i64, -16_i64]) & -14_i64) == 18_i64) { 1744 } else { 1745 });
        }
        1744 => {
            let _ = sub_194730(&[]);
            return Some(1745);
        }
        1745 => {
            let _ = ((l.v483.wrapping_add(8_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v483.wrapping_add(3_i64)), 0_i64);
            return Some(if (0_i64 != 2_i64) { 1746 } else { 1747 });
        }
        1746 => {
            let _ = sub_1946e0(&[]);
            return Some(1747);
        }
        1747 => {
            return Some(if (((0_i64 & 8_i64) != 0_i64) || ((0_i64 >= -16_i64) || (({ l.v491 = 0_i64; (l.v491 as i64) }) != _InterlockedCompareExchange64(&[0_i64, (0_i64.wrapping_add(16_i64)), 0_i64])))) { 1748 } else { 1749 });
        }
        1748 => {
            let _ = sub_1949a0(&[]);
            return Some(1749);
        }
        1749 => {
            let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 29_i64; 0_i64 }) }) }) });
            return Some(if ((_InterlockedExchangeAdd64(&[0_i64, -16_i64]) & -14_i64) == 18_i64) { 1750 } else { 1751 });
        }
        1750 => {
            let _ = sub_194730(&[]);
            return Some(1751);
        }
        1751 => {
            let _ = ((l.v483.wrapping_add(11_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v483.wrapping_add(72_i64)), 0_i64);
            return Some(if (0_i64 != 2_i64) { 1752 } else { 1753 });
        }
        1752 => {
            let _ = sub_1946e0(&[]);
            return Some(1753);
        }
        1753 => {
            return Some(if (((0_i64 & 8_i64) != 0_i64) || ((0_i64 >= -16_i64) || (({ l.v492 = 0_i64; (l.v492 as i64) }) != _InterlockedCompareExchange64(&[0_i64, (0_i64.wrapping_add(16_i64)), 0_i64])))) { 1754 } else { 1755 });
        }
        1754 => {
            let _ = sub_1949a0(&[]);
            return Some(1755);
        }
        1755 => {
            let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 25_i64; 0_i64 }) }) }) });
            return Some(if ((_InterlockedExchangeAdd64(&[0_i64, -16_i64]) & -14_i64) == 18_i64) { 1756 } else { 1757 });
        }
        1756 => {
            let _ = sub_194730(&[]);
            return Some(1757);
        }
        1757 => {
            let _ = ((l.v483.wrapping_add(14_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v483.wrapping_add(6_i64)), 0_i64);
            return Some(if (0_i64 != 2_i64) { 1758 } else { 1759 });
        }
        1758 => {
            let _ = sub_1946e0(&[]);
            return Some(1759);
        }
        1759 => {
            return Some(if (((0_i64 & 8_i64) != 0_i64) || ((0_i64 >= -16_i64) || (({ l.v493 = 0_i64; (l.v493 as i64) }) != _InterlockedCompareExchange64(&[0_i64, (0_i64.wrapping_add(16_i64)), 0_i64])))) { 1760 } else { 1761 });
        }
        _ => None,
    }
}

// split-helper 45/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=1760..1800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part44(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedCompareExchange8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1946e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_194730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1949a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_209230 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1760 => {
            let _ = sub_1949a0(&[]);
            return Some(1761);
        }
        1761 => {
            let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 27_i64; 0_i64 }) }) }) });
            return Some(if ((_InterlockedExchangeAdd64(&[0_i64, -16_i64]) & -14_i64) == 18_i64) { 1762 } else { 1763 });
        }
        1762 => {
            let _ = sub_194730(&[]);
            return Some(1763);
        }
        1763 => {
            let _ = ((l.v483.wrapping_add(17_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v483.wrapping_add(120_i64)), 0_i64);
            return Some(if (0_i64 != 2_i64) { 1764 } else { 1765 });
        }
        1764 => {
            let _ = sub_1946e0(&[]);
            return Some(1765);
        }
        1765 => {
            return Some(if (((0_i64 & 8_i64) != 0_i64) || ((0_i64 >= -16_i64) || (({ l.v494 = 0_i64; (l.v494 as i64) }) != _InterlockedCompareExchange64(&[0_i64, (0_i64.wrapping_add(16_i64)), 0_i64])))) { 1766 } else { 1767 });
        }
        1766 => {
            let _ = sub_1949a0(&[]);
            return Some(1767);
        }
        1767 => {
            let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 24_i64; 0_i64 }) }) }) });
            return Some(if ((_InterlockedExchangeAdd64(&[0_i64, -16_i64]) & -14_i64) == 18_i64) { 1768 } else { 1769 });
        }
        1768 => {
            let _ = sub_194730(&[]);
            return Some(1769);
        }
        1769 => {
            let _ = ((l.v483.wrapping_add(20_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v483.wrapping_add(9_i64)), 0_i64);
            l.v662 = (l.v483 as u64);
            l.v661 = (l.v483.wrapping_add(168_i64));
            let _ = ((l.v671 as i64), 7_i64);
            return Some(1773);
        }
        1770 => {
            return Some(1771);
        }
        1771 => {
            l.v409 = ((l.v1104 as i64).wrapping_add(1_i64));
            let _ = ((l.v671 as i64), ((l.v1104 as i64).wrapping_add(0_i64)));
            l.v661 = (((l.v1104 as i64).wrapping_add(1_i64)).wrapping_add((24_i64.wrapping_mul(l.v1105))));
            l.v662 = (((l.v1104 as i64).wrapping_add(1_i64)) as u64);
            return Some(if (l.v1105 != 0_i64) { 1772 } else { 1856 });
        }
        1772 => {
            return Some(1773);
        }
        1773 => {
            l.v495 = (l.v662 as i64);
            return Some(1774);
        }
        1774 => {
            l.v409 = (l.v495.wrapping_add(3_i64));
            l.v496 = l.v495;
            return Some(if (l.v495 == -1_i64) { 1775 } else { 1777 });
        }
        1775 => {
            return Some(1855);
        }
        1776 => {
            return Some(1777);
        }
        1777 => {
            l.v497 = (l.v495.wrapping_add(1_i64));
            let _ = (0_i64, (l.v495.wrapping_add(2_i64)));
            return Some(if (0_i64 != 0_i64) { 1778 } else { 1786 });
        }
        1778 => {
            let _ = (l.v1506, 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v1506);
            let _ = sub_225270(&[0_i64, 1_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if (_InterlockedCompareExchange8(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 1779 } else { 1785 });
        }
        1779 => {
            return Some(1780);
        }
        1780 => {
            return Some(if (0_i64 == 0_i64) { 1781 } else { 1783 });
        }
        1781 => {
            return Some(1792);
        }
        1782 => {
            return Some(1783);
        }
        1783 => {
            return Some(1795);
        }
        1784 => {
            return Some(1785);
        }
        1785 => {
            return Some(1790);
        }
        1786 => {
            return Some(if (_InterlockedCompareExchange8(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 1787 } else { 1789 });
        }
        1787 => {
            return Some(1780);
        }
        1788 => {
            return Some(1789);
        }
        1789 => {
            return Some(1790);
        }
        1790 => {
            let _ = sub_209230(&[0_i64]);
            return Some(if (0_i64 == 0_i64) { 1791 } else { 1794 });
        }
        1791 => {
            return Some(1792);
        }
        1792 => {
            l.v499 = 1_i64;
            return Some(1799);
        }
        1793 => {
            return Some(1794);
        }
        1794 => {
            return Some(1795);
        }
        1795 => {
            l.v498 = malloc(&[0_i64]);
            return Some(if (l.v498 == 0_i64) { 1796 } else { 1798 });
        }
        1796 => {
            return Some(1368);
        }
        1797 => {
            return Some(1798);
        }
        1798 => {
            l.v499 = l.v498;
            let _ = memcpy(&[l.v498, l.v497, 0_i64]);
            return Some(1799);
        }
        1799 => {
            l.v500 = 0_i64;
            return Some(if (0_i64 == 0_i64) { 1800 } else { 1801 });
        }
        _ => None,
    }
}

// split-helper 46/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=1800..1840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part45(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let posix_memalign = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d2530 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aa8c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_208fc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5e7af0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1800 => {
            let _ = sub_224400(&[0_i64]);
            return Some(1801);
        }
        1801 => {
            l.v501 = 0_i64;
            l.v502 = (3_i64.wrapping_mul(l.v500));
            let _ = ((0_i64.wrapping_add((8_i64.wrapping_mul(l.v502)))), 0_i64);
            let _ = ((l.v501.wrapping_add(((8_i64.wrapping_mul(l.v502)).wrapping_add(8_i64)))), l.v499);
            let _ = ((l.v501.wrapping_add(((8_i64.wrapping_mul(l.v502)).wrapping_add(16_i64)))), 0_i64);
            let _ = (0_i64, (l.v500.wrapping_add(1_i64)));
            return Some(if ((_InterlockedExchangeAdd8(&[0_i64, 255_i64]) & 2_i64) != 0_i64) { 1802 } else { 1806 });
        }
        1802 => {
            let _ = sub_208fc0(&[0_i64]);
            return Some(if (0_i64 == 2_i64) { 1803 } else { 1805 });
        }
        1803 => {
            return Some(1812);
        }
        1804 => {
            return Some(1805);
        }
        1805 => {
            return Some(1810);
        }
        1806 => {
            return Some(if (0_i64 == 2_i64) { 1807 } else { 1809 });
        }
        1807 => {
            return Some(1812);
        }
        1808 => {
            return Some(1809);
        }
        1809 => {
            return Some(1810);
        }
        1810 => {
            let _ = sub_1aa8c0(&[]);
            return Some(1811);
        }
        1811 => {
            return Some(1812);
        }
        1812 => {
            l.v503 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
            return Some(if (l.v503 == 0_i64) { 1811 } else { 1813 });
        }
        1813 => {
            l.v504 = (__OFSUB__(&[0_i64, 1_i64]) != 0_i64);
            let _ = (((l.v663 as i64).wrapping_add(0_i64)), l.v497);
            return Some(if (0_i64 == 1_i64) { 1814 } else { 1833 });
        }
        1814 => {
            l.v505 = 0_i64;
            l.v506 = _InterlockedIncrement64(&[0_i64]);
            return Some(if ((((if (l.v506 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v504 as i64)) | (if (l.v506 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 1815 } else { 1817 });
        }
        1815 => {
            return Some(1959);
        }
        1816 => {
            return Some(1817);
        }
        1817 => {
            l.v507 = (l.v505.wrapping_add(98_i64));
            return Some(if (l.v507 != 0_i64) { 1818 } else { 1822 });
        }
        1818 => {
            return Some(if (_InterlockedIncrement64(&[l.v507]) <= 0_i64) { 1819 } else { 1821 });
        }
        1819 => {
            return Some(1959);
        }
        1820 => {
            return Some(1821);
        }
        1821 => {
            l.v508 = ((l.v505.wrapping_add(49_i64)) as i128);
            return Some(1823);
        }
        1822 => {
            l.v508 = (0_i64 as i128);
            return Some(1823);
        }
        1823 => {
            l.v666 = ((l.v508 as i64) as i128);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            l.v514 = (posix_memalign(&[0_i64, 128_i64, 2176_i64]) as i32);
            l.v515 = (0_i64.wrapping_add(0_i64));
            l.v516 = 0_i64;
            return Some(if ((l.v514 as i64) == 0_i64) { 1824 } else { 1825 });
        }
        1824 => {
            l.v516 = (0_i64.wrapping_add(0_i64));
            return Some(1825);
        }
        1825 => {
            return Some(if (l.v516 == 0_i64) { 1826 } else { 1828 });
        }
        1826 => {
            return Some(1846);
        }
        1827 => {
            return Some(1828);
        }
        1828 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 204_i64);
            let _ = ((l.v515.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v515.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v515.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.v515.wrapping_add(32_i64)), l.v505);
            let _ = ((l.v515.wrapping_add(40_i64)), l.v503);
            let _ = ((l.v515.wrapping_add(48_i64)), 0_i64);
            let _ = ((l.v515.wrapping_add(56_i64)), l.v496);
            let _ = ((l.v515.wrapping_add(64_i64)), ((l.v663 as i64).wrapping_add(0_i64)));
            let _ = ((l.v515.wrapping_add(72_i64)), 0_i64);
            let _ = ((l.v515.wrapping_add(2056_i64)), 0_i64);
            let _ = ((l.v515.wrapping_add(2064_i64)), 0_i64);
            let _ = ((l.v515.wrapping_add(2080_i64)), 0_i64);
            let _ = ((l.v515.wrapping_add(2096_i64)), (l.v666 as i64));
            l.v517 = sub_5e7af0(&[(l.v505.wrapping_add(62_i64)), l.v515]);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v503);
            l.v518 = (l.v505.wrapping_add(96_i64));
            return Some(if (l.v518 != 0_i64) { 1829 } else { 1830 });
        }
        1829 => {
            let _ = ({ let _ = (l.v518.wrapping_add((((((l.v505.wrapping_add(97_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
            return Some(1830);
        }
        1830 => {
            return Some(if (l.v517 != 0_i64) { 1831 } else { 1832 });
        }
        1831 => {
            let _ = sub_19d2530(&[(l.v505.wrapping_add(16_i64)), l.v517, 0_i64]);
            return Some(1832);
        }
        1832 => {
            return Some(1852);
        }
        1833 => {
            l.v509 = l.v496;
            l.v510 = 0_i64;
            l.v511 = _InterlockedIncrement64(&[0_i64]);
            return Some(if ((((if (l.v511 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v504 as i64)) | (if (l.v511 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 1834 } else { 1836 });
        }
        1834 => {
            return Some(1959);
        }
        1835 => {
            return Some(1836);
        }
        1836 => {
            l.v512 = (l.v510.wrapping_add(66_i64));
            return Some(if (l.v512 != 0_i64) { 1837 } else { 1841 });
        }
        1837 => {
            return Some(if (_InterlockedIncrement64(&[l.v512]) <= 0_i64) { 1838 } else { 1840 });
        }
        1838 => {
            return Some(1959);
        }
        1839 => {
            return Some(1840);
        }
        _ => None,
    }
}

// split-helper 47/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=1840..1880
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part46(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let posix_memalign = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1846ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d4920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5e7af0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1840 => {
            l.v513 = ((l.v510.wrapping_add(33_i64)) as i128);
            return Some(1842);
        }
        1841 => {
            l.v513 = (0_i64 as i128);
            return Some(1842);
        }
        1842 => {
            l.v666 = ((l.v513 as i64) as i128);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            l.v519 = (posix_memalign(&[0_i64, 128_i64, 2176_i64]) as i32);
            l.v520 = (0_i64.wrapping_add(0_i64));
            l.v516 = 0_i64;
            return Some(if ((l.v519 as i64) == 0_i64) { 1843 } else { 1844 });
        }
        1843 => {
            l.v516 = (0_i64.wrapping_add(0_i64));
            return Some(1844);
        }
        1844 => {
            return Some(if (l.v516 == 0_i64) { 1845 } else { 1847 });
        }
        1845 => {
            return Some(1846);
        }
        1846 => {
            let _ = sub_16c986(&[128_i64, 2176_i64]);
            return Some(1847);
        }
        1847 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 204_i64);
            let _ = ((l.v520.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v520.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v520.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.v520.wrapping_add(32_i64)), l.v510);
            let _ = ((l.v520.wrapping_add(40_i64)), l.v503);
            let _ = ((l.v520.wrapping_add(48_i64)), 0_i64);
            let _ = ((l.v520.wrapping_add(56_i64)), l.v509);
            let _ = ((l.v520.wrapping_add(64_i64)), ((l.v663 as i64).wrapping_add(0_i64)));
            let _ = ((l.v520.wrapping_add(72_i64)), 0_i64);
            let _ = ((l.v520.wrapping_add(2056_i64)), 0_i64);
            let _ = ((l.v520.wrapping_add(2064_i64)), 0_i64);
            let _ = ((l.v520.wrapping_add(2080_i64)), 0_i64);
            let _ = ((l.v520.wrapping_add(2096_i64)), (l.v666 as i64));
            l.v521 = sub_5e7af0(&[(l.v510.wrapping_add(39_i64)), l.v520]);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v503);
            l.v522 = (l.v510.wrapping_add(64_i64));
            return Some(if (l.v522 != 0_i64) { 1848 } else { 1849 });
        }
        1848 => {
            let _ = ({ let _ = (l.v522.wrapping_add((((((l.v510.wrapping_add(65_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
            return Some(1849);
        }
        1849 => {
            return Some(if (l.v521 != 0_i64) { 1850 } else { 1851 });
        }
        1850 => {
            let _ = sub_19d4920(&[0_i64, l.v521]);
            return Some(1851);
        }
        1851 => {
            return Some(1852);
        }
        1852 => {
            return Some(if (_InterlockedCompareExchange64(&[l.v516, 132_i64, 204_i64]) != 204_i64) { 1853 } else { 1854 });
        }
        1853 => {
            let _ = l.v516;
            return Some(1854);
        }
        1854 => {
            l.v495 = l.v409;
            return Some(if (l.v409 != l.v661) { 1774 } else { 1855 });
        }
        1855 => {
            return Some(1856);
        }
        1856 => {
            l.v410 = ((-6148914691236517205_i64.wrapping_mul((l.v661.wrapping_sub(l.v409)))) as u128);
            return Some(if (l.v661 != l.v409) { 1857 } else { 1862 });
        }
        1857 => {
            l.v411 = (({ let _d = 0_i64; if _d == 0 { 0_i64 } else { (l.v661.wrapping_sub(l.v409)).wrapping_div(_d) } }) as u64);
            l.v412 = (l.v409.wrapping_add(8_i64));
            return Some(1858);
        }
        1858 => {
            return Some(if ((l.v412.wrapping_sub(1_i64)) != 0_i64) { 1859 } else { 1860 });
        }
        1859 => {
            return Some(1860);
        }
        1860 => {
            l.v412 = (l.v412 as i64).wrapping_add(3_i64);
            l.v411 = (l.v411 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v411 as i64) != 0_i64) { 1858 } else { 1861 });
        }
        1861 => {
            return Some(1862);
        }
        1862 => {
            return Some(if ((l.v671 as i64) != 0_i64) { 1863 } else { 1864 });
        }
        1863 => {
            let _ = free(&[(l.v662 as i64)]);
            return Some(1864);
        }
        1864 => {
            let _ = ({ let _ = 0_i64; ({ let _ = l.v664; ((l.v410 as i64).wrapping_add(1_i64)) }) });
            let _ = (l.v978 as i64);
            return Some(if (__readfsbyte(&[4294967288_i64]) == 1_i64) { 1865 } else { 1866 });
        }
        1865 => {
            l.v416 = __readfsqword(&[4294967272_i64]);
            l.v417 = (__readfsqword(&[4294967280_i64]) as u64);
            return Some(1867);
        }
        1866 => {
            l.v416 = sub_1846ab0(&[l.v414, l.v415, l.v413]);
            l.v417 = ((l.v643 as i64) as u64);
            let _ = __writefsqword(&[4294967280_i64, (l.v643 as i64)]);
            let _ = __writefsbyte(&[4294967288_i64, 1_i64]);
            return Some(1867);
        }
        1867 => {
            l.v418 = (l.v416.wrapping_add(1_i64));
            let _ = __writefsqword(&[4294967272_i64, (l.v416.wrapping_add(1_i64))]);
            l.v419 = malloc(&[280_i64]);
            return Some(if (l.v419 == 0_i64) { 1868 } else { 1869 });
        }
        1868 => {
            let _ = sub_16c986(&[8_i64, 280_i64]);
            return Some(1869);
        }
        1869 => {
            l.v423 = l.v419;
            let _ = (l.v419, 0_i64);
            let _ = ((l.v419.wrapping_add(1_i64)), 8_i64);
            let _ = ((l.v419.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v419.wrapping_add(4_i64)), 8_i64);
            let _ = ((l.v419.wrapping_add(40_i64)), 0_i64);
            let _ = ((l.v419.wrapping_add(7_i64)), 4_i64);
            let _ = ((l.v419.wrapping_add(4_i64)), 0_i64);
            let _ = ((l.v419.wrapping_add(10_i64)), 4_i64);
            let _ = ((l.v419.wrapping_add(88_i64)), 0_i64);
            let _ = ((l.v419.wrapping_add(13_i64)), 4_i64);
            let _ = ((l.v419.wrapping_add(7_i64)), 0_i64);
            let _ = ((l.v419.wrapping_add(16_i64)), 4_i64);
            let _ = ((l.v419.wrapping_add(136_i64)), 0_i64);
            let _ = ((l.v419.wrapping_add(19_i64)), 4_i64);
            let _ = ((l.v419.wrapping_add(10_i64)), 0_i64);
            let _ = ((l.v419.wrapping_add(22_i64)), 4_i64);
            let _ = ((l.v419.wrapping_add(184_i64)), 0_i64);
            let _ = ((l.v419.wrapping_add(25_i64)), 8_i64);
            let _ = ((l.v419.wrapping_add(26_i64)), 0_i64);
            let _ = ((l.v419.wrapping_add(232_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v419.wrapping_add(216_i64)), 0_i64);
            let _ = ((l.v419.wrapping_add(31_i64)), l.v416);
            let _ = ((l.v419.wrapping_add(32_i64)), (l.v417 as i64));
            let _ = ((l.v419.wrapping_add(264_i64)), 0_i64);
            return Some(if (__readfsbyte(&[4294967288_i64]) != 1_i64) { 1870 } else { 1871 });
        }
        1870 => {
            l.v418 = sub_1846ab0(&[l.v421, l.v422, l.v420]);
            l.v417 = ((l.v644 as i64) as u64);
            let _ = __writefsqword(&[4294967280_i64, (l.v644 as i64)]);
            let _ = __writefsbyte(&[4294967288_i64, 1_i64]);
            return Some(1871);
        }
        1871 => {
            l.v888 = ((0_i64.wrapping_add(1_i64)) as i128);
            let _ = ((l.v887.wrapping_add(4_i64)), 0_i64);
            l.v799 = (0_i64 as i128);
            l.v798 = (0_i64 as i128);
            l.v725 = (0_i64 as i128);
            l.v726 = 0_i64;
            l.v797 = (0_i64 as i128);
            l.v424 = (l.v418.wrapping_add(8_i64));
            let _ = __writefsqword(&[4294967272_i64, (l.v418.wrapping_add(8_i64))]);
            l.v804 = (0_i64 as i128);
            l.v747 = (0_i64 as i128);
            l.v803 = (0_i64 as i128);
            l.v802 = (0_i64 as i128);
            l.v801 = (0_i64 as i128);
            l.v800 = (0_i64 as i128);
            let _ = __writefsqword(&[4294967272_i64, (l.v418.wrapping_add(9_i64))]);
            let _ = ((l.v1508.wrapping_add(7_i64)), 0_i64);
            let _ = ((l.v1508.wrapping_add(10_i64)), 0_i64);
            let _ = (l.v1509, 0_i64);
            let _ = (l.v1510, 0_i64);
            l.v1516 = (0_i64 as i128);
            l.v1518 = (0_i64 as i128);
            l.v1520 = (0_i64 as i128);
            l.v1522 = (0_i64 as i128);
            l.v1529 = (0_i64 as i128);
            l.v1530 = (0_i64 as i128);
            l.v1531 = (0_i64 as i128);
            let _ = __writefsqword(&[4294967272_i64, (l.v418.wrapping_add(13_i64))]);
            let _ = ((l.v1508.wrapping_add(5_i64)), 0_i64);
            let _ = ((l.v1508.wrapping_add(6_i64)), 0_i64);
            let _ = ((l.v1508.wrapping_add(9_i64)), 0_i64);
            let _ = ((l.v1508.wrapping_add(12_i64)), 0_i64);
            let _ = ((l.v1509.wrapping_add(16_i64)), 8_i64);
            let _ = ((l.v1510.wrapping_add(16_i64)), 4_i64);
            l.v1511 = 0_i64;
            l.v1513 = ((0_i64.wrapping_add(1_i64)) as i128);
            l.v1512 = (0_i64 as i128);
            l.v1514 = (l.v418.wrapping_add(9_i64));
            l.v1515 = ((l.v417 as i64) as u64);
            l.v1517 = 8_i64;
            l.v1519 = 8_i64;
            l.v1521 = 8_i64;
            l.v1523 = 8_i64;
            l.v1524 = (0_i64 as i128);
            l.v1525 = (0_i64 as i128);
            l.v1527 = (0_i64 as i128);
            l.v1528 = (0_i64 as u64);
            let _ = ((l.v1533 as i64), 0_i64);
            let _ = memset(&[l.v1532, 0_i64, 0_i64]);
            let _ = (((l.v1533 as i64).wrapping_add(1_i64)), 8_i64);
            let _ = memset(&[0_i64, 0_i64, 25_i64]);
            let _ = (((l.v1536 as i64).wrapping_add(0_i64)), -2_i64);
            l.v1541 = ((0_i64.wrapping_add(1_i64)) as i128);
            l.v1540 = (0_i64 as i128);
            let _ = ((l.v1542 as i64), (l.v418.wrapping_add(10_i64)));
            let _ = (((l.v1542 as i64).wrapping_add(1_i64)), (l.v417 as i64));
            l.v1543 = (0_i64 as i128);
            l.v1544 = ((0_i64.wrapping_add(1_i64)) as i128);
            let _ = ((l.v1545 as i64), (l.v418.wrapping_add(11_i64)));
            let _ = (((l.v1545 as i64).wrapping_add(1_i64)), (l.v417 as i64));
            let _ = (l.v1506, 0_i64);
            let _ = ((l.v1506.wrapping_add(24_i64)), 0_i64);
            let _ = (((l.v1507 as i64).wrapping_add(1_i64)), 0_i64);
            l.v1538 = (0_i64 as i32);
            l.v1539 = (0_i64 as i32);
            let _ = ((l.v1548.wrapping_add(1_i64)), 0_i64);
            l.v1549 = 0_i64;
            l.v1547 = ((0_i64.wrapping_add(1_i64)) as i128);
            l.v1546 = (0_i64 as i128);
            let _ = (((l.v1548.wrapping_add(0_i64)).wrapping_add(0_i64)), (l.v418.wrapping_add(12_i64)));
            let _ = (((l.v1548.wrapping_add(0_i64)).wrapping_add(1_i64)), (l.v417 as i64));
            let _ = ((l.v1508.wrapping_add(1_i64)), 0_i64);
            l.v1550 = (0_i64 as i8);
            let _ = ((l.v1535.wrapping_add(0_i64)), -1_i64);
            l.v767 = (0_i64 as i128);
            l.v765 = (0_i64 as i128);
            l.v763 = (0_i64 as i128);
            l.v761 = (0_i64 as i128);
            l.v759 = (0_i64 as i128);
            l.v755 = (0_i64 as i128);
            l.v751 = (0_i64 as i128);
            l.v773 = (0_i64 as i128);
            let _ = ((l.v774 as i64), 0_i64);
            l.v753 = (0_i64 as i128);
            let _ = ((l.v754 as i64), 0_i64);
            l.v846 = ((0_i64.wrapping_add(2_i64)) as i128);
            l.v845 = (0_i64 as i128);
            l.v844 = ((l.v1533 as i64) as i128);
            let _ = qmemcpy(&[l.v1099, l.v1537, 56_i64]);
            l.v1098 = ((l.v1536 as i64) as i128);
            let _ = (((l.v869.wrapping_add(4_i64)).wrapping_add(4_i64)), (l.v1542 as i64));
            let _ = (((l.v869.wrapping_add(2_i64)).wrapping_add(4_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v869.wrapping_add(4_i64)), 0_i64);
            let _ = (0_i64, (l.v1545 as i64));
            let _ = (0_i64, 0_i64);
            let _ = ((l.v727.wrapping_add(2_i64)), (l.v1506.wrapping_add(16_i64)));
            let _ = (l.v727, l.v1506);
            let _ = ((l.v727.wrapping_add(5_i64)), (l.v1507 as i64));
            let _ = ((l.v727.wrapping_add(3_i64)), (l.v1506.wrapping_add(24_i64)));
            l.v749 = (0_i64 as i128);
            l.v736 = (_mm_loadu_si128(&[l.v1548]) as i128);
            l.v735 = ((0_i64.wrapping_add(1_i64)) as i128);
            l.v734 = (0_i64 as i128);
            let _ = ((l.v852.wrapping_add(3_i64)), _mm_loadu_si128(&[(l.v1508.wrapping_add(3_i64))]));
            let _ = ((l.v852.wrapping_add(1_i64)), (l.v1508.wrapping_add(1_i64)));
            let _ = qmemcpy(&[l.v733, l.v1535, 24_i64]);
            let _ = (l.v1508.wrapping_add(5_i64));
            let _ = ((l.v666 as i64), l.v418);
            return Some(if (__readfsbyte(&[4294967288_i64]) == 1_i64) { 1872 } else { 1873 });
        }
        1872 => {
            l.v428 = (__readfsqword(&[4294967272_i64]) as u64);
            l.v429 = (__readfsqword(&[4294967280_i64]) as u64);
            return Some(1874);
        }
        1873 => {
            l.v428 = (sub_1846ab0(&[l.v426, l.v427, l.v425]) as u64);
            l.v429 = ((l.v645 as i64) as u64);
            let _ = __writefsqword(&[4294967280_i64, (l.v645 as i64)]);
            let _ = __writefsbyte(&[4294967288_i64, 1_i64]);
            return Some(1874);
        }
        1874 => {
            l.v662 = ((l.v428 as i64) as u64);
            let _ = __writefsqword(&[4294967272_i64, ((l.v428 as i64).wrapping_add(3_i64))]);
            l.v771 = (0_i64 as i128);
            l.v769 = (0_i64 as i128);
            l.v430 = malloc(&[40_i64]);
            return Some(if (l.v430 == 0_i64) { 1875 } else { 1877 });
        }
        1875 => {
            return Some(1876);
        }
        1876 => {
            let _ = sub_16c986(&[8_i64, 40_i64]);
            return Some(1877);
        }
        1877 => {
            l.v431 = l.v430;
            let _ = ((l.v671 as i64), (l.v429 as i64));
            let _ = (l.v430, 1_i64);
            let _ = ((l.v430.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v430.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v430.wrapping_add(4_i64)), 0_i64);
            let _ = memset(&[(l.v853.wrapping_add(6_i64)), 0_i64, 32_i64]);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            l.v791 = (0_i64 as i128);
            l.v775 = (0_i64 as i128);
            l.v789 = (0_i64 as i128);
            l.v787 = (0_i64 as i128);
            l.v973 = (0_i64 as i128);
            let _ = memset(&[0_i64, 0_i64, 0_i64]);
            l.v975 = (0_i64 as i128);
            l.v976 = 0_i64;
            let _ = memset(&[(l.v867.wrapping_add(1_i64)), 0_i64, 32_i64]);
            let _ = memset(&[(l.v1506.wrapping_add(8_i64)), 0_i64, 32_i64]);
            l.v1507 = (0_i64 as i128);
            let _ = memset(&[l.v1508, 0_i64, 0_i64]);
            l.v795 = (0_i64 as i128);
            let _ = ((l.v796 as i64), 0_i64);
            l.v785 = (0_i64 as i128);
            l.v783 = (0_i64 as i128);
            l.v781 = (0_i64 as i128);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            l.v713 = ((((((l.v713 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as i128);
            let _ = ((((((l.v713 as i64) as u64) >> 32) as u8) as i64), 0_i64);
            l.v779 = (0_i64 as i128);
            l.v777 = (0_i64 as i128);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = memset(&[(0_i64.wrapping_add(1_i64)), 0_i64, 24_i64]);
            let _ = ((l.v866.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v857.wrapping_add(8_i64)), 0_i64);
            let _ = memset(&[(0_i64.wrapping_add(1_i64)), 0_i64, 20_i64]);
            l.v432 = malloc(&[0_i64]);
            return Some(if (l.v432 == 0_i64) { 1878 } else { 1880 });
        }
        1878 => {
            return Some(1626);
        }
        1879 => {
            return Some(1880);
        }
        _ => None,
    }
}

// split-helper 48/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=1880..1920
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part47(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1846ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68290 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1880 => {
            l.v433 = l.v432;
            l.v434 = malloc(&[51200_i64]);
            return Some(if (l.v434 == 0_i64) { 1881 } else { 1886 });
        }
        1881 => {
            return Some(1882);
        }
        1882 => {
            let _ = sub_16c973(&[8_i64, 51200_i64]);
            return Some(1883);
        }
        1883 => {
            let _ = sub_16c973(&[8_i64, 128_i64]);
            return Some(1884);
        }
        1884 => {
            let _ = sub_16c973(&[1_i64, 64_i64]);
            return Some(1906);
        }
        1885 => {
            return Some(1886);
        }
        1886 => {
            l.v435 = l.v434;
            l.v667 = malloc(&[1024_i64]);
            return Some(if (l.v667 == 0_i64) { 1887 } else { 1889 });
        }
        1887 => {
            return Some(2018);
        }
        1888 => {
            return Some(1889);
        }
        1889 => {
            let _ = (((l.v679 as i64).wrapping_add(0_i64)), malloc(&[128_i64]));
            return Some(if (((l.v679 as i64).wrapping_add(0_i64)) == 0_i64) { 1890 } else { 1892 });
        }
        1890 => {
            return Some(1883);
        }
        1891 => {
            return Some(1892);
        }
        1892 => {
            let _ = (((l.v670 as i64).wrapping_add(0_i64)), malloc(&[256_i64]));
            return Some(if (((l.v670 as i64).wrapping_add(0_i64)) == 0_i64) { 1893 } else { 1895 });
        }
        1893 => {
            return Some(53);
        }
        1894 => {
            return Some(1895);
        }
        1895 => {
            let _ = ((l.v673 as i64), malloc(&[256_i64]));
            return Some(if ((l.v673 as i64) == 0_i64) { 1896 } else { 1898 });
        }
        1896 => {
            return Some(53);
        }
        1897 => {
            return Some(1898);
        }
        1898 => {
            l.v665 = malloc(&[256_i64]);
            return Some(if (l.v665 == 0_i64) { 1899 } else { 1901 });
        }
        1899 => {
            return Some(53);
        }
        1900 => {
            return Some(1901);
        }
        1901 => {
            l.v669 = malloc(&[64_i64]);
            return Some(if (l.v669 == 0_i64) { 1902 } else { 1904 });
        }
        1902 => {
            return Some(1884);
        }
        1903 => {
            return Some(1904);
        }
        1904 => {
            l.v681 = l.v424;
            let _ = (((l.v703 as i64).wrapping_add(0_i64)), malloc(&[24_i64]));
            return Some(if (((l.v703 as i64).wrapping_add(0_i64)) == 0_i64) { 1905 } else { 1910 });
        }
        1905 => {
            return Some(1906);
        }
        1906 => {
            let _ = sub_16c973(&[1_i64, 24_i64]);
            return Some(1907);
        }
        1907 => {
            let _ = sub_16c973(&[1_i64, 1024_i64]);
            return Some(1908);
        }
        1908 => {
            let _ = sub_16c973(&[8_i64, 3264_i64]);
            return Some(2023);
        }
        1909 => {
            return Some(1910);
        }
        1910 => {
            l.v668 = l.v431;
            l.v859 = (0_i64 as i128);
            l.v858 = (0_i64 as i128);
            let _ = ((l.v860 as i64), 0_i64);
            l.v793 = (0_i64 as i128);
            let _ = memset(&[l.v977, 0_i64, 64_i64]);
            let _ = ((((((l.v712 as i64) as u64) >> 16) as u8) as i64), 0_i64);
            l.v712 = ((((((l.v712 as i64) >> 16) << 16) | ((0_i64 as u16) as i64))) as i128);
            l.v714 = ((((((l.v714 as i64) >> 32) << 32) | ((16843009_i64 as u32) as i64))) as i128);
            let _ = ((((((l.v714 as i64) as u64) >> 32) as u16) as i64), 257_i64);
            let _ = memset(&[(l.v854.wrapping_add(7_i64)), 0_i64, 24_i64]);
            l.v436 = malloc(&[8_i64]);
            return Some(if (l.v436 == 0_i64) { 1911 } else { 1912 });
        }
        1911 => {
            let _ = sub_16c986(&[8_i64, 8_i64]);
            return Some(1912);
        }
        1912 => {
            l.v437 = l.v436;
            let _ = (l.v436, 4607182418800017408_i64);
            l.v438 = malloc(&[1_i64]);
            return Some(if ((l.v438 == 0_i64) || ({ let _ = ({ l.v439 = l.v438; (l.v439 as i64) }); ({ let _ = ({ let _ = l.v438; 1_i64 }); (({ l.v440 = malloc(&[1_i64]); (l.v440 as i64) }) == 0_i64) }) })) { 1913 } else { 1914 });
        }
        1913 => {
            let _ = sub_16c986(&[1_i64, 1_i64]);
            return Some(1914);
        }
        1914 => {
            let _ = (((l.v686 as i64).wrapping_add(0_i64)), l.v440);
            let _ = (l.v440, 0_i64);
            l.v680 = malloc(&[2304_i64]);
            return Some(if (l.v680 == 0_i64) { 1915 } else { 1917 });
        }
        1915 => {
            return Some(56);
        }
        1916 => {
            return Some(1917);
        }
        1917 => {
            l.v672 = (sub_b68290(&[l.v443, l.v444, l.v441, l.v442, l.v445]) as f64);
            l.v693 = l.v435;
            return Some(if (__readfsbyte(&[4294967288_i64]) == 1_i64) { 1918 } else { 1919 });
        }
        1918 => {
            l.v449 = __readfsqword(&[4294967272_i64]);
            l.v685 = (__readfsqword(&[4294967280_i64]) as u64);
            return Some(1920);
        }
        1919 => {
            l.v449 = sub_1846ab0(&[l.v447, l.v448, l.v446]);
            l.v685 = ((l.v646 as i64) as u64);
            let _ = __writefsqword(&[4294967280_i64, (l.v646 as i64)]);
            let _ = __writefsbyte(&[4294967288_i64, 1_i64]);
            return Some(1920);
        }
        _ => None,
    }
}

// split-helper 49/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=1920..1960
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part48(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let posix_memalign = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1846ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aa8c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1920 => {
            let _ = (((l.v711 as i64).wrapping_add(0_i64)), l.v449);
            let _ = __writefsqword(&[4294967272_i64, (l.v449.wrapping_add(1_i64))]);
            let _ = memcpy(&[((l.v1104 as i64).wrapping_add(1_i64)), (l.v978 as i64), 464_i64]);
            l.v968 = (0_i64 as i128);
            l.v967 = ((l.v799 as i64) as i128);
            l.v966 = ((l.v798 as i64) as i128);
            l.v965 = (0_i64 as i128);
            l.v964 = (0_i64 as i128);
            l.v963 = ((l.v797 as i64) as i128);
            let _ = qmemcpy(&[l.v961, l.v887, 0_i64]);
            l.v962 = ((l.v888 as i64) as i128);
            l.v886 = l.v726;
            l.v885 = ((l.v725 as i64) as i128);
            l.v925 = ((l.v747 as i64) as i128);
            l.v924 = ((l.v804 as i64) as i128);
            l.v923 = ((l.v803 as i64) as i128);
            l.v922 = ((l.v802 as i64) as i128);
            l.v921 = ((l.v801 as i64) as i128);
            l.v920 = ((l.v800 as i64) as i128);
            let _ = qmemcpy(&[(l.v903.wrapping_add(7_i64)), l.v727, 48_i64]);
            let _ = qmemcpy(&[l.v896, l.v852, 40_i64]);
            l.v960 = ((l.v767 as i64) as i128);
            l.v959 = ((l.v765 as i64) as i128);
            l.v958 = ((l.v763 as i64) as i128);
            l.v957 = ((l.v761 as i64) as i128);
            l.v956 = ((l.v759 as i64) as i128);
            l.v955 = ((l.v755 as i64) as i128);
            l.v954 = ((l.v751 as i64) as i128);
            l.v884 = (l.v774 as i64);
            l.v883 = ((l.v773 as i64) as i128);
            l.v882 = (l.v754 as i64);
            l.v881 = ((l.v753 as i64) as i128);
            l.v953 = ((l.v846 as i64) as i128);
            l.v952 = ((l.v845 as i64) as i128);
            l.v951 = ((l.v844 as i64) as i128);
            let _ = qmemcpy(&[l.v880, l.v733, 24_i64]);
            let _ = qmemcpy(&[l.v746, l.v1099, 56_i64]);
            l.v745 = ((l.v1098 as i64) as i128);
            let _ = qmemcpy(&[l.v891, l.v869, 52_i64]);
            l.v950 = (0_i64 as i128);
            let _ = (0_i64, 0_i64);
            l.v948 = ((l.v736 as i64) as i128);
            l.v947 = ((l.v735 as i64) as i128);
            l.v946 = ((l.v734 as i64) as i128);
            l.v945 = ((l.v749 as i64) as i128);
            l.v944 = ((l.v771 as i64) as i128);
            l.v943 = ((l.v769 as i64) as i128);
            l.v942 = (0_i64 as i128);
            l.v919 = (0_i64 as i128);
            l.v879 = (0_i64.wrapping_add(2_i64));
            l.v878 = (0_i64 as i128);
            let _ = (0_i64, 0_i64);
            let _ = qmemcpy(&[l.v877, l.v866, 24_i64]);
            let _ = qmemcpy(&[l.v876, l.v857, 24_i64]);
            let _ = qmemcpy(&[l.v897, 0_i64, 28_i64]);
            l.v940 = (0_i64 as i128);
            l.v939 = ((l.v791 as i64) as i128);
            l.v938 = ((l.v789 as i64) as i128);
            l.v937 = ((l.v787 as i64) as i128);
            l.v901 = l.v976;
            l.v900 = ((l.v975 as i64) as i128);
            let _ = (0_i64, 0_i64);
            l.v898 = ((l.v973 as i64) as i128);
            let _ = memcpy(&[l.v1102, l.v1506, 160_i64]);
            l.v874 = ((l.v795 as i64) as i128);
            l.v875 = (l.v796 as i64);
            l.v936 = ((l.v785 as i64) as i128);
            l.v935 = ((l.v783 as i64) as i128);
            l.v934 = ((l.v781 as i64) as i128);
            l.v933 = ((l.v779 as i64) as i128);
            l.v932 = ((l.v777 as i64) as i128);
            l.v931 = (0_i64 as i128);
            let _ = qmemcpy(&[l.v895, l.v867, 40_i64]);
            let _ = qmemcpy(&[l.v890, l.v853, 38_i64]);
            l.v872 = (0_i64 as i128);
            l.v873 = (0_i64.wrapping_add(2_i64));
            l.v930 = ((l.v775 as i64) as i128);
            l.v870 = (0_i64 as i128);
            l.v871 = (0_i64.wrapping_add(2_i64));
            let _ = memset(&[(l.v889.wrapping_add(8_i64)), 0_i64, 17_i64]);
            l.v690 = ((((((l.v713 as i64) as u64) >> 32) as u8) as i64) as i8);
            l.v689 = ((l.v713 as i64) as i32);
            l.v929 = ((l.v793 as i64) as i128);
            l.v894 = (l.v860 as i64);
            l.v893 = ((l.v859 as i64) as i128);
            l.v892 = ((l.v858 as i64) as i128);
            l.v450 = (_mm_load_si128(&[(l.v977.wrapping_add(1_i64))]) as i128);
            l.v928 = (((l.v977.wrapping_add(1_i64)).wrapping_add(2_i64)) as i128);
            l.v927 = ((l.v450 as i64) as i128);
            let _ = (0_i64, (l.v977.wrapping_add(0_i64)));
            l.v695 = ((((((l.v714 as i64) as u64) >> 32) as u16) as i64) as i16);
            l.v694 = ((l.v714 as i64) as i32);
            l.v675 = ((((((l.v712 as i64) as u64) >> 16) as u8) as i64) as i8);
            l.v674 = ((l.v712 as i64) as i16);
            let _ = memset(&[l.v702, 0_i64, 7_i64]);
            let _ = (((l.v902.wrapping_add(1_i64)).wrapping_add(7_i64)), _mm_loadu_si128(&[(l.v854.wrapping_add(15_i64))]));
            let _ = (l.v902, l.v854);
            l.v918 = (0_i64 as i128);
            l.v916 = (0_i64 as i128);
            l.v915 = (0_i64 as i128);
            l.v914 = (0_i64 as i128);
            l.v913 = (0_i64 as i128);
            l.v912 = (0_i64 as i128);
            l.v911 = (0_i64 as i128);
            l.v917 = (0_i64 as i128);
            l.v910 = (0_i64 as i128);
            l.v909 = (0_i64 as i128);
            l.v451 = malloc(&[2304_i64]);
            return Some(if (l.v451 == 0_i64) { 1921 } else { 1923 });
        }
        1921 => {
            return Some(56);
        }
        1922 => {
            return Some(1923);
        }
        1923 => {
            l.v452 = l.v451;
            l.v676 = malloc(&[1024_i64]);
            return Some(if (l.v676 == 0_i64) { 1924 } else { 1926 });
        }
        1924 => {
            return Some(1907);
        }
        1925 => {
            return Some(1926);
        }
        1926 => {
            l.v453 = malloc(&[24_i64]);
            return Some(if (l.v453 == 0_i64) { 1927 } else { 1928 });
        }
        1927 => {
            let _ = sub_16c986(&[8_i64, 24_i64]);
            return Some(1928);
        }
        1928 => {
            l.v831 = l.v452;
            let _ = (l.v453, 1_i64);
            let _ = ((l.v453.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v453.wrapping_add(16_i64)), 0_i64);
            l.v832 = (l.v453 as u64);
            return Some(if (__readfsbyte(&[4294967288_i64]) == 1_i64) { 1929 } else { 1930 });
        }
        1929 => {
            l.v457 = __readfsqword(&[4294967272_i64]);
            l.v717 = l.v457;
            l.v691 = __readfsqword(&[4294967280_i64]);
            l.v716 = (l.v691 as u64);
            return Some(1931);
        }
        1930 => {
            l.v457 = sub_1846ab0(&[l.v455, l.v456, l.v454]);
            let _ = __writefsqword(&[4294967280_i64, l.v647]);
            let _ = __writefsbyte(&[4294967288_i64, 1_i64]);
            l.v717 = l.v457;
            l.v691 = l.v647;
            l.v716 = (l.v647 as u64);
            return Some(1931);
        }
        1931 => {
            l.v458 = ((l.v457.wrapping_add(1_i64)) as u64);
            let _ = __writefsqword(&[4294967272_i64, (l.v458 as i64)]);
            l.v459 = malloc(&[3264_i64]);
            return Some(if (l.v459 == 0_i64) { 1932 } else { 1934 });
        }
        1932 => {
            return Some(1908);
        }
        1933 => {
            return Some(1934);
        }
        1934 => {
            l.v829 = l.v459;
            l.v830 = l.v439;
            l.v688 = (0_i64 as i8);
            l.v687 = (0_i64 as i32);
            l.v463 = (0_i64 as i128);
            l.v747 = (0_i64 as i128);
            l.v748 = 0_i64;
            l.v970 = (0_i64 as i128);
            l.v969 = (0_i64 as i128);
            let _ = memset(&[(l.v854.wrapping_add(4_i64)), 0_i64, 40_i64]);
            return Some(if (__readfsbyte(&[4294967288_i64]) == 0_i64) { 1935 } else { 1936 });
        }
        1935 => {
            l.v648 = sub_1846ab0(&[l.v461, l.v462, l.v460]);
            l.v463 = (0_i64 as i128);
            l.v458 = (l.v648 as u64);
            l.v691 = l.v649;
            let _ = __writefsqword(&[4294967280_i64, l.v649]);
            let _ = __writefsbyte(&[4294967288_i64, 1_i64]);
            return Some(1936);
        }
        1936 => {
            let _ = __writefsqword(&[4294967272_i64, ((l.v458 as i64).wrapping_add(1_i64))]);
            l.v971 = ((l.v463 as i64) as i128);
            l.v972 = ((l.v463 as i64) as i128);
            l.v749 = ((l.v463 as i64) as i128);
            l.v750 = 0_i64;
            let _ = (l.v1506, 0_i64);
            return Some(if ((posix_memalign(&[l.v1506, 128_i64, 512_i64]) != 0_i64) || ({ let _ = ({ l.v467 = l.v1506; (l.v467 as i64) }); (l.v1506 == 0_i64) })) { 1937 } else { 1938 });
        }
        1937 => {
            let _ = sub_16c986(&[128_i64, 512_i64]);
            return Some(1938);
        }
        1938 => {
            l.v825 = ((l.v458 as i64) as u64);
            let _ = ((l.v1506.wrapping_add(256_i64)), 0_i64);
            let _ = ((l.v467.wrapping_add(260_i64)), 0_i64);
            let _ = ((l.v467.wrapping_add(264_i64)), 0_i64);
            let _ = (l.v467, 0_i64);
            let _ = ((l.v467.wrapping_add(128_i64)), 0_i64);
            let _ = ((l.v467.wrapping_add(272_i64)), 8_i64);
            let _ = ((l.v467.wrapping_add(280_i64)), 0_i64);
            let _ = ((l.v467.wrapping_add(296_i64)), 8_i64);
            let _ = ((l.v467.wrapping_add(304_i64)), 0_i64);
            let _ = ((l.v467.wrapping_add(312_i64)), 1_i64);
            let _ = ((l.v467.wrapping_add(384_i64)), 1_i64);
            let _ = ((l.v467.wrapping_add(392_i64)), 1_i64);
            let _ = ((l.v467.wrapping_add(400_i64)), 0_i64);
            l.v828 = ((l.v417 as i64) as u64);
            l.v827 = l.v433;
            l.v826 = l.v437;
            return Some(if (__readfsbyte(&[4294967288_i64]) == 1_i64) { 1939 } else { 1940 });
        }
        1939 => {
            l.v468 = __readfsqword(&[4294967272_i64]);
            l.v469 = (__readfsqword(&[4294967280_i64]) as u64);
            return Some(1941);
        }
        1940 => {
            l.v468 = sub_1846ab0(&[l.v465, l.v466, l.v464]);
            l.v469 = ((l.v650 as i64) as u64);
            let _ = __writefsqword(&[4294967280_i64, (l.v650 as i64)]);
            let _ = __writefsbyte(&[4294967288_i64, 1_i64]);
            return Some(1941);
        }
        1941 => {
            let _ = (((l.v727.wrapping_add(2_i64)).wrapping_add(7_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v727.wrapping_add(7_i64)), _mm_load_si128(&[0_i64]));
            let _ = (((l.v869.wrapping_add(2_i64)).wrapping_add(7_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v869.wrapping_add(7_i64)), (l.v727.wrapping_add(7_i64)));
            let _ = (((l.v887.wrapping_add(2_i64)).wrapping_add(7_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v887.wrapping_add(7_i64)), (l.v727.wrapping_add(7_i64)));
            let _ = __writefsqword(&[4294967272_i64, (l.v468.wrapping_add(4_i64))]);
            let _ = ((((l.v977.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add(3_i64)), (l.v727.wrapping_add(7_i64)));
            let _ = ((((l.v977.wrapping_add(0_i64)).wrapping_add(2_i64)).wrapping_add(7_i64)), (0_i64.wrapping_add(1_i64)));
            l.v470 = malloc(&[40_i64]);
            return Some(if (l.v470 == 0_i64) { 1942 } else { 1944 });
        }
        1942 => {
            return Some(1876);
        }
        1943 => {
            return Some(1944);
        }
        1944 => {
            l.v471 = l.v470;
            let _ = (l.v470, 1_i64);
            let _ = ((l.v470.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v470.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v470.wrapping_add(8_i64)), 0_i64);
            let _ = qmemcpy(&[l.v1506, l.v727, 39_i64]);
            let _ = (((l.v979.wrapping_add(1_i64)).wrapping_add(7_i64)), ((l.v869.wrapping_add(3_i64)).wrapping_add(7_i64)));
            let _ = (l.v979, (l.v869.wrapping_add(2_i64)));
            l.v978 = (l.v869 as i128);
            let _ = (((0_i64.wrapping_add(1_i64)).wrapping_add(7_i64)), ((l.v887.wrapping_add(3_i64)).wrapping_add(7_i64)));
            let _ = (0_i64, (l.v887.wrapping_add(2_i64)));
            l.v973 = (l.v887 as i128);
            let _ = qmemcpy(&[l.v1099, ((l.v977.wrapping_add(0_i64)).wrapping_add(2_i64)), 23_i64]);
            l.v1098 = ((l.v977.wrapping_add(0_i64)) as i128);
            l.v472 = malloc(&[288_i64]);
            return Some(if (l.v472 == 0_i64) { 1945 } else { 1946 });
        }
        1945 => {
            let _ = sub_16c986(&[8_i64, 288_i64]);
            return Some(1946);
        }
        1946 => {
            l.v19 = (l.v472 as u64);
            l.v824 = l.v423;
            let _ = (l.v472, 1_i64);
            let _ = ((l.v472.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v472.wrapping_add(2_i64)), 1_i64);
            let _ = ((l.v472.wrapping_add(3_i64)), l.v467);
            let _ = ((l.v472.wrapping_add(4_i64)), 1_i64);
            let _ = ((l.v472.wrapping_add(5_i64)), l.v467);
            let _ = ((l.v472.wrapping_add(6_i64)), l.v471);
            let _ = ((l.v472.wrapping_add(7_i64)), 1_i64);
            let _ = ((l.v472.wrapping_add(64_i64)), 0_i64);
            let _ = qmemcpy(&[(l.v472.wrapping_add(65_i64)), l.v1506, 39_i64]);
            let _ = ((l.v472.wrapping_add(13_i64)), l.v468);
            let _ = ((l.v472.wrapping_add(14_i64)), (l.v469 as i64));
            let _ = ((l.v472.wrapping_add(120_i64)), 0_i64);
            l.v473 = (l.v979 as i128);
            let _ = ((l.v472.wrapping_add(121_i64)), (l.v978 as i64));
            let _ = ((l.v472.wrapping_add(137_i64)), (l.v473 as i64));
            let _ = ((l.v472.wrapping_add(19_i64)), ((l.v979.wrapping_add(1_i64)).wrapping_add(7_i64)));
            let _ = ((l.v472.wrapping_add(20_i64)), (l.v468.wrapping_add(1_i64)));
            let _ = ((l.v472.wrapping_add(21_i64)), (l.v469 as i64));
            let _ = ((l.v472.wrapping_add(176_i64)), 0_i64);
            let _ = ((l.v472.wrapping_add(26_i64)), ((0_i64.wrapping_add(1_i64)).wrapping_add(7_i64)));
            l.v474 = ((l.v973 as i64) as i128);
            let _ = ((l.v472.wrapping_add(193_i64)), 0_i64);
            let _ = ((l.v472.wrapping_add(177_i64)), (l.v474 as i64));
            let _ = ((l.v472.wrapping_add(27_i64)), (l.v468.wrapping_add(2_i64)));
            let _ = ((l.v472.wrapping_add(28_i64)), (l.v469 as i64));
            let _ = ((l.v472.wrapping_add(232_i64)), 0_i64);
            let _ = ((l.v472.wrapping_add(33_i64)), (((l.v1099.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add(7_i64)));
            l.v475 = (_mm_load_si128(&[(l.v1098 as i64)]) as i128);
            let _ = ((l.v472.wrapping_add(249_i64)), _mm_load_si128(&[l.v1099]));
            let _ = ((l.v472.wrapping_add(233_i64)), (l.v475 as i64));
            let _ = ((l.v472.wrapping_add(34_i64)), (l.v468.wrapping_add(3_i64)));
            let _ = ((l.v472.wrapping_add(35_i64)), (l.v469 as i64));
            return Some(if (0_i64 != 2_i64) { 1947 } else { 1948 });
        }
        1947 => {
            let _ = sub_1aa8c0(&[]);
            return Some(1948);
        }
        1948 => {
            return Some(1949);
        }
        1949 => {
            l.v476 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
            return Some(if (l.v476 == 0_i64) { 1949 } else { 1950 });
        }
        1950 => {
            l.v477 = (__OFSUB__(&[0_i64, 1_i64]) != 0_i64);
            return Some(if (0_i64 == 1_i64) { 1951 } else { 1972 });
        }
        1951 => {
            l.v478 = 0_i64;
            l.v479 = _InterlockedIncrement64(&[0_i64]);
            return Some(if ((((if (l.v479 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v477 as i64)) | (if (l.v479 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 1952 } else { 1954 });
        }
        1952 => {
            return Some(1959);
        }
        1953 => {
            return Some(1954);
        }
        1954 => {
            l.v480 = ((l.v478.wrapping_add(49_i64)).wrapping_add(0_i64));
            return Some(if (l.v480 != 0_i64) { 1955 } else { 1960 });
        }
        1955 => {
            return Some(if (_InterlockedIncrement64(&[l.v480]) > 0_i64) { 1956 } else { 1958 });
        }
        1956 => {
            l.v481 = (_mm_load_si128(&[(l.v478.wrapping_add(49_i64))]) as i128);
            return Some(1961);
        }
        1957 => {
            return Some(1958);
        }
        1958 => {
            return Some(1959);
        }
        1959 => {
            let _ = BUG(&[]);
            return Some(1960);
        }
        _ => None,
    }
}

// split-helper 50/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=1960..2000
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part49(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let posix_memalign = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1846ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d2530 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d4920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1960 => {
            l.v481 = (0_i64 as i128);
            return Some(1961);
        }
        1961 => {
            l.v663 = ((l.v481 as i64) as i128);
            let _ = (l.v1506, 0_i64);
            l.v523 = (posix_memalign(&[l.v1506, 128_i64, 128_i64]) as i32);
            l.v524 = 0_i64;
            l.v525 = l.v1506;
            return Some(if ((l.v523 as i64) == 0_i64) { 1962 } else { 1963 });
        }
        1962 => {
            l.v524 = l.v1506;
            return Some(1963);
        }
        1963 => {
            return Some(if (l.v524 != 0_i64) { 1964 } else { 1970 });
        }
        1964 => {
            let _ = (l.v1506, 204_i64);
            let _ = ((l.v525.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v525.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v525.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.v525.wrapping_add(32_i64)), l.v478);
            let _ = ((l.v525.wrapping_add(40_i64)), l.v476);
            let _ = ((l.v525.wrapping_add(48_i64)), 0_i64);
            let _ = ((l.v525.wrapping_add(56_i64)), 0_i64);
            let _ = ((l.v525.wrapping_add(80_i64)), 0_i64);
            let _ = ((l.v525.wrapping_add(96_i64)), 0_i64);
            let _ = ((l.v525.wrapping_add(112_i64)), (l.v663 as i64));
            l.v526 = ({ let _ = (l.v478.wrapping_add(31_i64)); l.v525 });
            let _ = (l.v1506, l.v476);
            l.v527 = ((l.v478.wrapping_add(48_i64)).wrapping_add(0_i64));
            return Some(if (l.v527 != 0_i64) { 1965 } else { 1966 });
        }
        1965 => {
            let _ = ({ let _ = (l.v527.wrapping_add(((((((l.v478.wrapping_add(48_i64)).wrapping_add(1_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); l.v1506 });
            return Some(1966);
        }
        1966 => {
            l.v528 = l.v683;
            return Some(if (l.v526 != 0_i64) { 1967 } else { 1968 });
        }
        1967 => {
            let _ = sub_19d2530(&[(l.v478.wrapping_add(8_i64)), l.v526, 0_i64]);
            return Some(1968);
        }
        1968 => {
            return Some(1991);
        }
        1969 => {
            return Some(1970);
        }
        1970 => {
            return Some(1971);
        }
        1971 => {
            let _ = sub_16c986(&[128_i64, 128_i64]);
            return Some(1972);
        }
        1972 => {
            l.v484 = 0_i64;
            l.v485 = _InterlockedIncrement64(&[0_i64]);
            return Some(if ((((if (l.v485 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v477 as i64)) | (if (l.v485 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 1973 } else { 1975 });
        }
        1973 => {
            return Some(1959);
        }
        1974 => {
            return Some(1975);
        }
        1975 => {
            l.v486 = ((l.v484.wrapping_add(33_i64)).wrapping_add(0_i64));
            return Some(if (l.v486 != 0_i64) { 1976 } else { 1980 });
        }
        1976 => {
            return Some(if (_InterlockedIncrement64(&[l.v486]) <= 0_i64) { 1977 } else { 1979 });
        }
        1977 => {
            return Some(1959);
        }
        1978 => {
            return Some(1979);
        }
        1979 => {
            l.v487 = (_mm_load_si128(&[(l.v484.wrapping_add(33_i64))]) as i128);
            return Some(1981);
        }
        1980 => {
            l.v487 = (0_i64 as i128);
            return Some(1981);
        }
        1981 => {
            l.v663 = ((l.v487 as i64) as i128);
            let _ = (l.v1506, 0_i64);
            l.v529 = (posix_memalign(&[l.v1506, 128_i64, 128_i64]) as i32);
            l.v524 = 0_i64;
            l.v530 = l.v1506;
            return Some(if ((l.v529 as i64) == 0_i64) { 1982 } else { 1983 });
        }
        1982 => {
            l.v524 = l.v1506;
            return Some(1983);
        }
        1983 => {
            return Some(if (l.v524 == 0_i64) { 1984 } else { 1986 });
        }
        1984 => {
            return Some(1971);
        }
        1985 => {
            return Some(1986);
        }
        1986 => {
            let _ = (l.v1506, 204_i64);
            let _ = ((l.v530.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v530.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v530.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.v530.wrapping_add(32_i64)), l.v484);
            let _ = ((l.v530.wrapping_add(40_i64)), l.v476);
            let _ = ((l.v530.wrapping_add(48_i64)), 0_i64);
            let _ = ((l.v530.wrapping_add(56_i64)), 0_i64);
            let _ = ((l.v530.wrapping_add(80_i64)), 0_i64);
            let _ = ((l.v530.wrapping_add(96_i64)), 0_i64);
            let _ = ((l.v530.wrapping_add(112_i64)), (l.v663 as i64));
            l.v531 = ({ let _ = ((l.v484.wrapping_add(19_i64)).wrapping_add(1_i64)); l.v530 });
            let _ = (l.v1506, l.v476);
            l.v532 = ((l.v484.wrapping_add(32_i64)).wrapping_add(0_i64));
            return Some(if (l.v532 != 0_i64) { 1987 } else { 1988 });
        }
        1987 => {
            let _ = ({ let _ = (l.v532.wrapping_add(((((((l.v484.wrapping_add(32_i64)).wrapping_add(1_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); l.v1506 });
            return Some(1988);
        }
        1988 => {
            l.v528 = l.v683;
            return Some(if (l.v531 != 0_i64) { 1989 } else { 1990 });
        }
        1989 => {
            let _ = sub_19d4920(&[0_i64, l.v531]);
            return Some(1990);
        }
        1990 => {
            return Some(1991);
        }
        1991 => {
            return Some(if (_InterlockedCompareExchange64(&[l.v524, 132_i64, 204_i64]) != 204_i64) { 1992 } else { 1993 });
        }
        1992 => {
            let _ = l.v524;
            return Some(1993);
        }
        1993 => {
            l.v533 = malloc(&[10240_i64]);
            return Some(if (l.v533 != 0_i64) { 1994 } else { 2022 });
        }
        1994 => {
            l.v534 = (l.v533 as u64);
            l.v535 = sub_18308d0(&[1_i64]);
            l.v537 = ((l.v536 as i64) as i32);
            l.v798 = (0_i64 as i128);
            l.v797 = (0_i64 as i128);
            l.v714 = (0_i64 as i128);
            l.v713 = (0_i64 as i128);
            l.v712 = (0_i64 as i128);
            let _ = memcpy(&[l.v1506, (l.v1551 as i64), 8832_i64]);
            l.v538 = malloc(&[1024_i64]);
            return Some(if (l.v538 != 0_i64) { 1995 } else { 2017 });
        }
        1995 => {
            l.v822 = ((l.v534 as i64) as u64);
            l.v710 = ((l.v537 as i64) as i32);
            l.v823 = l.v538;
            return Some(if (__readfsbyte(&[4294967288_i64]) == 1_i64) { 1996 } else { 1997 });
        }
        1996 => {
            l.v20 = __readfsqword(&[4294967272_i64]);
            l.v21 = (__readfsqword(&[4294967280_i64]) as u64);
            return Some(1998);
        }
        1997 => {
            l.v20 = sub_1846ab0(&[l.v540, l.v541, l.v539]);
            l.v21 = ((l.v651 as i64) as u64);
            let _ = __writefsqword(&[4294967280_i64, (l.v651 as i64)]);
            let _ = __writefsbyte(&[4294967288_i64, 1_i64]);
            return Some(1998);
        }
        1998 => {
            l.v683 = l.v528;
            let _ = (0_i64, (l.v20.wrapping_add(13_i64)));
            let _ = __writefsqword(&[4294967272_i64, (l.v20.wrapping_add(13_i64))]);
            l.v542 = malloc(&[48_i64]);
            return Some(if (l.v542 == 0_i64) { 1999 } else { 2001 });
        }
        1999 => {
            return Some(1619);
        }
        _ => None,
    }
}

// split-helper 51/51 | addr=0x5c6690 | source=crates/kr-app/src/play/mod.rs:301 | blocks=2000..2026
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5c6690_part50(l: &mut Locals5C6690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1846ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2000 => {
            return Some(2001);
        }
        2001 => {
            l.v821 = l.v535;
            let _ = (l.v542, 1_i64);
            let _ = ((l.v542.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v542.wrapping_add(4_i64)), 0_i64);
            let _ = ((l.v542.wrapping_add(20_i64)), 0_i64);
            let _ = ((l.v542.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v542.wrapping_add(4_i64)), 8_i64);
            l.v820 = l.v542;
            let _ = ((l.v542.wrapping_add(5_i64)), 0_i64);
            l.v546 = ((l.v21 as i64) as u64);
            return Some(if (__readfsbyte(&[4294967288_i64]) == 0_i64) { 2002 } else { 2003 });
        }
        2002 => {
            let _ = (0_i64, sub_1846ab0(&[l.v544, l.v545, l.v543]));
            l.v546 = ((l.v652 as i64) as u64);
            let _ = __writefsqword(&[4294967280_i64, (l.v652 as i64)]);
            let _ = __writefsbyte(&[4294967288_i64, 1_i64]);
            return Some(2003);
        }
        2003 => {
            let _ = ((l.v857.wrapping_add(20_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v857.wrapping_add(4_i64)), 0_i64);
            l.v799 = (0_i64 as i128);
            let _ = __writefsqword(&[4294967272_i64, (0_i64.wrapping_add(2_i64))]);
            l.v547 = malloc(&[72_i64]);
            return Some(if (l.v547 != 0_i64) { 2004 } else { 2015 });
        }
        2004 => {
            l.v3 = l.v547;
            let _ = (l.v547, 1_i64);
            let _ = ((l.v547.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v547.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v547.wrapping_add(3_i64)), -1_i64);
            l.v548 = ((__readfsqword(&[0_i64]).wrapping_sub(5064_i64)) as u64);
            l.v549 = (__readfsbyte(&[4294962520_i64]) as u8);
            l.v819 = ((l.v546 as i64) as u64);
            return Some(if ((l.v549 as i64) == 0_i64) { 2005 } else { 2010 });
        }
        2005 => {
            return Some(if (__readfsqword(&[4294962232_i64]) != 0_i64) { 2006 } else { 2008 });
        }
        2006 => {
            return Some(1591);
        }
        2007 => {
            return Some(2008);
        }
        2008 => {
            return Some(1593);
        }
        2009 => {
            return Some(2010);
        }
        2010 => {
            return Some(if ((l.v549 as i64) != 2_i64) { 2011 } else { 2013 });
        }
        2011 => {
            return Some(1589);
        }
        2012 => {
            return Some(2013);
        }
        2013 => {
            return Some(1598);
        }
        2014 => {
            return Some(2015);
        }
        2015 => {
            return Some(1621);
        }
        2016 => {
            return Some(2017);
        }
        2017 => {
            return Some(2018);
        }
        2018 => {
            let _ = sub_16c973(&[8_i64, 1024_i64]);
            return Some(2019);
        }
        2019 => {
            let _ = sub_16c973(&[1_i64, l.v720]);
            return Some(2020);
        }
        2020 => {
            let _ = sub_16c973(&[1_i64, l.v719]);
            return Some(1624);
        }
        2021 => {
            return Some(2022);
        }
        2022 => {
            return Some(2023);
        }
        2023 => {
            let _ = sub_16c973(&[8_i64, 10240_i64]);
            return Some(2024);
        }
        2024 => {
            l.v660 = (sub_16c973(&[8_i64, 168_i64]) as f64);
            l._ret = (l.v660 as i64);
            return None;
        }
        2025 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x5c6690 | size=52914B | source=crates/kr-app/src/play/mod.rs:301
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_5c6690(mut a1: i128) -> i64 {
    let mut l = Locals5C6690 {
        a1,
        si128: 0_i128,
        v10: 0_i64,
        v100: 0_i64,
        v1000: 0_i64,
        v1001: 0_i64,
        v1002: 0_i128,
        v1003: 0_i64,
        v1004: 0_i128,
        v1005: 0_i64,
        v1006: 0_i64,
        v1007: 0_i64,
        v1008: 0_i64,
        v1009: 0_i64,
        v101: 0_i64,
        v1010: 0_i128,
        v1011: 0_i128,
        v1012: 0_i64,
        v1013: 0_i128,
        v1014: 0_i64,
        v1015: 0_i64,
        v1016: 0_i64,
        v1017: 0_i128,
        v1018: 0_i64,
        v1019: 0_i128,
        v102: 0_i64,
        v1020: 0_i64,
        v1023: 0_i128,
        v1024: 0_i128,
        v1025: 0_i64,
        v1026: 0_i128,
        v1027: 0_i64,
        v1028: 0_i128,
        v1029: 0_i128,
        v103: 0_i64,
        v1030: 0_i64,
        v1031: 0_i128,
        v1032: 0_i128,
        v1033: 0_i128,
        v1034: 0_i128,
        v1035: 0_i64,
        v1036: 0_i128,
        v1037: 0_i128,
        v1038: 0_i64,
        v1039: 0_i128,
        v104: 0_i64,
        v1040: 0_i64,
        v1041: 0_i128,
        v1042: 0_i64,
        v1043: 0_i128,
        v1044: 0_i64,
        v1045: 0_i128,
        v1046: 0_i64,
        v1047: 0_i64,
        v1048: 0_i128,
        v1049: 0_i64,
        v105: 0_i64,
        v1050: 0_i128,
        v1051: 0_i64,
        v1053: 0_i64,
        v1054: 0_i128,
        v1055: 0_i64,
        v1056: 0_i64,
        v1057: 0_i128,
        v1058: 0_i128,
        v1059: 0_i128,
        v106: 0_i64,
        v1060: 0_i128,
        v1061: 0_i128,
        v1062: 0_i128,
        v1063: 0_i128,
        v1064: 0_i128,
        v1065: 0_i128,
        v1066: 0_i128,
        v1067: 0_i128,
        v1068: 0_i128,
        v1069: 0_i64,
        v107: 0_i64,
        v1070: 0_i64,
        v1072: 0_i128,
        v1073: 0_i64,
        v1074: 0_i128,
        v1075: 0_i128,
        v1076: 0_i128,
        v1077: 0_i64,
        v1078: 0_i128,
        v1079: 0_i64,
        v108: 0_i64,
        v1080: 0_i128,
        v1081: 0_i64,
        v1082: 0_i128,
        v1083: 0_i128,
        v1084: 0_i64,
        v1085: 0_i64,
        v1086: 0_i64,
        v1087: 0_i16,
        v1088: 0_u32,
        v1089: 0_i8,
        v109: 0_i64,
        v1090: 0_i32,
        v1091: 0_i8,
        v1092: 0_i64,
        v1093: 0_i64,
        v1094: 0_i32,
        v1095: 0_i8,
        v1096: 0_i8,
        v1097: 0_i64,
        v1098: 0_i128,
        v1099: 0_i64,
        v11: 0_i64,
        v110: 0_i64,
        v1100: 0_u64,
        v1101: 0_i64,
        v1102: 0_i64,
        v1103: 0_i64,
        v1104: 0_i128,
        v1105: 0_i64,
        v1107: 0_i128,
        v1108: 0_i64,
        v1109: 0_i64,
        v111: false,
        v1110: 0_i64,
        v1111: 0_i64,
        v1112: 0_i64,
        v1113: 0_i64,
        v1114: 0_i64,
        v1115: 0_i128,
        v1116: 0_i64,
        v1117: 0_i64,
        v1118: 0_i64,
        v1119: 0_i64,
        v112: 0_i64,
        v1120: 0_i64,
        v1121: 0_i64,
        v1122: 0_i128,
        v1123: 0_i64,
        v1124: 0_i64,
        v1125: 0_i128,
        v1126: 0_i64,
        v1127: 0_i128,
        v1128: 0_i64,
        v1129: 0_i128,
        v113: 0_i64,
        v1130: 0_i64,
        v1131: 0_i128,
        v1132: 0_i64,
        v1133: 0_i64,
        v1134: 0_i8,
        v1135: 0_u8,
        v1136: 0_i64,
        v1137: 0_i64,
        v1138: 0_i64,
        v1139: 0_i64,
        v114: 0_i8,
        v1140: 0_i64,
        v1141: 0_i64,
        v1142: 0_i64,
        v1143: 0_i64,
        v1144: 0_i64,
        v1145: 0_i64,
        v1146: 0_i64,
        v1147: 0_i64,
        v1148: 0_i64,
        v1149: 0_i64,
        v115: 0_i8,
        v1150: 0_i64,
        v1151: 0_i64,
        v1152: 0_i64,
        v1153: 0_i64,
        v1154: 0_i64,
        v1155: 0_i64,
        v1156: 0_i64,
        v1157: 0_i64,
        v1158: 0_i64,
        v1159: 0_i64,
        v116: 0_i64,
        v1160: 0_i64,
        v1161: 0_i64,
        v1162: 0_i64,
        v1163: 0_i64,
        v1164: 0_i64,
        v1165: 0_i64,
        v1166: 0_i64,
        v1167: 0_i64,
        v1168: 0_i64,
        v1169: 0_i64,
        v117: 0_i128,
        v1170: 0_i64,
        v1171: 0_i64,
        v1172: 0_i64,
        v1173: 0_i64,
        v1174: 0_i64,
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
        v1184: 0_i64,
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
        v1195: 0_i64,
        v1196: 0_i64,
        v1197: 0_i64,
        v1198: 0_i64,
        v1199: 0_i64,
        v12: 0_i64,
        v120: 0_i64,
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
        v1222: 0_i64,
        v1223: 0_i64,
        v1224: 0_i64,
        v1225: 0_i64,
        v1226: 0_i64,
        v1227: 0_i64,
        v1228: 0_i64,
        v1229: 0_i64,
        v123: 0_i64,
        v1230: 0_i64,
        v1231: 0_i64,
        v1232: 0_i64,
        v1233: 0_i64,
        v1234: 0_i64,
        v1235: 0_i64,
        v1236: 0_i64,
        v1237: 0_i64,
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
        v125: 0_i64,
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
        v126: 0_i64,
        v1260: 0_i64,
        v1261: 0_i64,
        v1262: 0_i64,
        v1263: 0_i64,
        v1264: 0_i64,
        v1265: 0_i64,
        v1266: 0_i64,
        v1267: 0_i64,
        v1268: 0_i64,
        v1269: 0_i64,
        v127: 0_i64,
        v1270: 0_i64,
        v1271: 0_i64,
        v1272: 0_i64,
        v1273: 0_i64,
        v1274: 0_i64,
        v1275: 0_i64,
        v1276: 0_i64,
        v1277: 0_i64,
        v1278: 0_i64,
        v1279: 0_i64,
        v128: 0_i64,
        v1280: 0_i64,
        v1281: 0_i64,
        v1282: 0_i64,
        v1283: 0_i64,
        v1284: 0_i64,
        v1285: 0_i64,
        v1286: 0_i64,
        v1287: 0_i64,
        v1288: 0_i64,
        v1289: 0_i64,
        v129: 0_i64,
        v1290: 0_i64,
        v1291: 0_i64,
        v1292: 0_i64,
        v1293: 0_i64,
        v1294: 0_i64,
        v1295: 0_i64,
        v1296: 0_i64,
        v1297: 0_i64,
        v1298: 0_i64,
        v1299: 0_i64,
        v13: 0_i64,
        v130: 0_i64,
        v1300: 0_i64,
        v1301: 0_i64,
        v1302: 0_i64,
        v1303: 0_i64,
        v1304: 0_i64,
        v1305: 0_i64,
        v1306: 0_i64,
        v1307: 0_i64,
        v1308: 0_i64,
        v1309: 0_i64,
        v131: 0_i64,
        v1310: 0_i64,
        v1311: 0_i64,
        v1312: 0_i64,
        v1313: 0_i64,
        v1314: 0_i64,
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
        v1327: 0_i64,
        v1328: 0_i64,
        v1329: 0_i64,
        v133: 0_i64,
        v1330: 0_i64,
        v1331: 0_i64,
        v1332: 0_i64,
        v1333: 0_i64,
        v1334: 0_i64,
        v1335: 0_i64,
        v1336: 0_i64,
        v1337: 0_i64,
        v1338: 0_i64,
        v1339: 0_i64,
        v134: 0_i64,
        v1340: 0_i64,
        v1341: 0_i64,
        v1342: 0_i64,
        v1343: 0_i64,
        v1344: 0_i64,
        v1345: 0_i64,
        v1346: 0_i64,
        v1347: 0_i64,
        v1348: 0_i64,
        v1349: 0_i64,
        v135: 0_i64,
        v1350: 0_i64,
        v1351: 0_i64,
        v1352: 0_i64,
        v1353: 0_i64,
        v1354: 0_i64,
        v1355: 0_i64,
        v1356: 0_i64,
        v1357: 0_i64,
        v1358: 0_i64,
        v1359: 0_i64,
        v136: false,
        v1360: 0_i64,
        v1361: 0_i64,
        v1362: 0_i64,
        v1363: 0_i64,
        v1364: 0_i64,
        v1365: 0_i64,
        v1366: 0_i64,
        v1367: 0_i64,
        v1368: 0_i64,
        v1369: 0_i64,
        v137: 0_i64,
        v1370: 0_i64,
        v1371: 0_i64,
        v1372: 0_i64,
        v1373: 0_i64,
        v1374: 0_i64,
        v1375: 0_i64,
        v1376: 0_i64,
        v1377: 0_i64,
        v1378: 0_i64,
        v1379: 0_i64,
        v138: 0_i64,
        v1380: 0_i64,
        v1381: 0_i64,
        v1382: 0_i64,
        v1383: 0_i64,
        v1384: 0_i64,
        v1385: 0_i64,
        v1386: 0_i64,
        v1387: 0_i64,
        v1388: 0_i64,
        v1389: 0_i64,
        v139: 0_i64,
        v1390: 0_i64,
        v1391: 0_i64,
        v1392: 0_i64,
        v1393: 0_i64,
        v1394: 0_i64,
        v1395: 0_i64,
        v1396: 0_i64,
        v1397: 0_i64,
        v1398: 0_i64,
        v1399: 0_i64,
        v14: 0_i64,
        v140: 0_i128,
        v1400: 0_i64,
        v1401: 0_i64,
        v1402: 0_i64,
        v1403: 0_i64,
        v1404: 0_i64,
        v1405: 0_i64,
        v1406: 0_i64,
        v1407: 0_i64,
        v1408: 0_i64,
        v1409: 0_i64,
        v141: 0_i64,
        v1410: 0_i64,
        v1411: 0_i64,
        v1412: 0_i64,
        v1413: 0_i64,
        v1414: 0_i64,
        v1415: 0_i64,
        v1416: 0_i64,
        v1417: 0_i64,
        v1418: 0_i64,
        v1419: 0_i64,
        v142: 0_i64,
        v1420: 0_i64,
        v1421: 0_i64,
        v1422: 0_i64,
        v1423: 0_i64,
        v1424: 0_i64,
        v1425: 0_i64,
        v1426: 0_i64,
        v1427: 0_i64,
        v1428: 0_i64,
        v1429: 0_i64,
        v143: 0_i64,
        v1430: 0_i64,
        v1431: 0_i64,
        v1432: 0_i64,
        v1433: 0_i64,
        v1434: 0_i64,
        v1435: 0_i8,
        v1436: 0_i128,
        v1437: 0_i64,
        v1438: 0_i128,
        v1439: 0_i128,
        v1440: 0_i64,
        v1441: 0_i16,
        v1442: 0_i8,
        v1443: 0_i128,
        v1444: 0_i128,
        v1445: 0_i128,
        v1446: 0_i128,
        v1447: 0_i16,
        v1448: 0_i8,
        v1449: 0_i8,
        v145: 0_i32,
        v1450: 0_i64,
        v1451: 0_i64,
        v1452: 0_i64,
        v1453: 0_i16,
        v1454: 0_i64,
        v1455: 0_i64,
        v1456: 0_i64,
        v1457: 0_i64,
        v1458: 0_i64,
        v1459: 0_i64,
        v146: 0_i64,
        v1460: 0_i64,
        v1461: 0_i64,
        v1462: 0_i64,
        v1463: 0_i128,
        v1464: 0_i32,
        v1465: 0.0_f64,
        v1466: 0_i64,
        v1467: 0_i64,
        v1468: 0_i64,
        v1469: 0_i64,
        v147: 0_i64,
        v1470: 0_i64,
        v1472: 0_i128,
        v1473: 0_i32,
        v1474: 0_i16,
        v1475: 0_i8,
        v1476: 0_i128,
        v1478: 0_i128,
        v1479: 0_i32,
        v148: 0_i64,
        v1480: 0_i16,
        v1481: 0_i8,
        v1482: 0_i64,
        v1483: 0_i128,
        v1484: 0_i128,
        v1485: 0_i128,
        v1486: 0_i64,
        v1487: 0_i128,
        v1488: 0_i64,
        v1489: 0_i128,
        v149: 0_i64,
        v1490: 0_i64,
        v1491: 0_i64,
        v1492: 0_i64,
        v1493: 0_i32,
        v1494: 0_i32,
        v1495: 0_i32,
        v1496: 0_i32,
        v1497: 0_i8,
        v1498: 0_i8,
        v1499: 0_i16,
        v15: 0_i64,
        v150: 0_i64,
        v1500: 0_i8,
        v1501: 0_i8,
        v1502: 0_i64,
        v1503: 0_i32,
        v1504: 0_i64,
        v1505: 0_i32,
        v1506: 0_i64,
        v1507: 0_i128,
        v1508: 0_i64,
        v1509: 0_i64,
        v151: 0_i8,
        v1510: 0_i64,
        v1511: 0_i64,
        v1512: 0_i128,
        v1513: 0_i128,
        v1514: 0_i64,
        v1515: 0_u64,
        v1516: 0_i128,
        v1517: 0_i64,
        v1518: 0_i128,
        v1519: 0_i64,
        v152: 0_u64,
        v1520: 0_i128,
        v1521: 0_i64,
        v1522: 0_i128,
        v1523: 0_i64,
        v1524: 0_i128,
        v1525: 0_i128,
        v1526: 0_i64,
        v1527: 0_i128,
        v1528: 0_u64,
        v1529: 0_i128,
        v153: 0_i32,
        v1530: 0_i128,
        v1531: 0_i128,
        v1532: 0_i64,
        v1533: 0_i128,
        v1535: 0_i64,
        v1536: 0_i128,
        v1537: 0_i64,
        v1538: 0_i32,
        v1539: 0_i32,
        v154: 0_i64,
        v1540: 0_i128,
        v1541: 0_i128,
        v1542: 0_i128,
        v1543: 0_i128,
        v1544: 0_i128,
        v1545: 0_i128,
        v1546: 0_i128,
        v1547: 0_i128,
        v1548: 0_i64,
        v1549: 0_i64,
        v155: 0_i64,
        v1550: 0_i8,
        v1551: 0_i128,
        v1552: 0_i128,
        v1553: 0_i64,
        v1554: 0_i32,
        v1555: 0_i8,
        v1556: 0_i64,
        v1557: 0_i128,
        v1558: 0_i128,
        v1559: 0_i8,
        v156: 0_i8,
        v1560: 0_i8,
        v1561: 0_i16,
        v1562: 0_i8,
        v157: 0_u64,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_i64,
        v160: 0_i64,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0_i64,
        v165: 0_i64,
        v166: 0_i64,
        v167: 0_u32,
        v168: 0_u32,
        v169: 0_i64,
        v17: 0_i64,
        v170: 0_i64,
        v171: 0_u64,
        v172: 0_i64,
        v173: 0_i128,
        v174: 0_i128,
        v176: 0_i64,
        v177: 0.0_f64,
        v178: 0_i128,
        v179: 0_i64,
        v18: 0_u64,
        v180: 0_u32,
        v182: 0_i64,
        v183: 0_i8,
        v184: 0_i64,
        v185: 0_u64,
        v187: 0_i64,
        v188: 0_i64,
        v189: 0_i64,
        v19: 0_u64,
        v190: 0_i64,
        v191: 0_i64,
        v192: 0_i128,
        v193: 0_i64,
        v194: 0_u64,
        v195: 0_i64,
        v196: 0_i64,
        v197: 0_u8,
        v198: 0_i128,
        v199: 0_i64,
        v20: 0_i64,
        v200: 0_i64,
        v201: 0_i64,
        v202: 0_i32,
        v203: 0_i64,
        v204: 0_i64,
        v205: 0_i64,
        v206: 0_i8,
        v207: 0_i64,
        v208: 0_i64,
        v209: 0_i64,
        v21: 0_u64,
        v210: 0_i64,
        v211: 0_i64,
        v212: 0_i64,
        v213: 0_i64,
        v214: 0_i64,
        v215: 0_u64,
        v216: 0_i64,
        v217: 0_i64,
        v218: 0_i64,
        v219: 0_i64,
        v22: 0_i64,
        v220: 0_u64,
        v221: 0_i64,
        v222: 0_i32,
        v223: 0_i8,
        v224: false,
        v225: 0_i64,
        v226: 0_i64,
        v227: 0_u64,
        v228: 0_u64,
        v229: 0_i64,
        v23: 0_i64,
        v230: 0_u64,
        v231: 0_i64,
        v232: 0_u64,
        v233: 0_i64,
        v234: 0_i64,
        v235: 0_u64,
        v236: 0_i64,
        v237: 0_i32,
        v238: 0_i64,
        v239: 0_i32,
        v24: 0_i32,
        v240: 0_i32,
        v241: 0_i32,
        v242: 0_i32,
        v243: 0_i64,
        v244: 0_i64,
        v245: 0_i64,
        v246: 0_i64,
        v247: 0_i64,
        v248: 0_i64,
        v249: 0_i64,
        v25: 0_i8,
        v250: 0_u64,
        v251: 0_u64,
        v252: 0_i64,
        v253: 0_i32,
        v254: 0_i8,
        v255: 0_i64,
        v256: 0_i64,
        v257: 0_i64,
        v258: 0_i64,
        v259: 0_i64,
        v26: 0_i64,
        v260: 0_i64,
        v261: 0_i64,
        v262: 0_u64,
        v263: 0_u64,
        v264: 0_i64,
        v265: 0_i32,
        v266: 0_i8,
        v267: 0_i64,
        v268: 0_i64,
        v269: 0_i64,
        v27: 0_i64,
        v270: 0.0_f64,
        v271: 0_i128,
        v272: 0.0_f32,
        v273: 0_i64,
        v274: 0_i64,
        v275: 0_i64,
        v276: 0_i64,
        v277: 0_i64,
        v278: 0_i64,
        v279: 0_u64,
        v28: 0_i64,
        v280: 0_u64,
        v281: 0_i64,
        v282: 0_i32,
        v283: 0_i8,
        v284: 0_i64,
        v285: 0_i64,
        v286: 0_i64,
        v287: 0.0_f64,
        v288: 0_i128,
        v289: 0.0_f32,
        v29: 0_i64,
        v290: 0_i64,
        v291: 0_i64,
        v292: 0_i64,
        v293: 0_i64,
        v294: 0_i64,
        v295: 0_i64,
        v296: 0_u64,
        v297: 0_u64,
        v298: 0_i64,
        v299: 0_i32,
        v3: 0_i64,
        v30: 0_i64,
        v300: 0_i8,
        v301: 0_i64,
        v302: 0_i64,
        v303: 0_i64,
        v304: 0_i64,
        v305: 0.0_f64,
        v306: 0_i128,
        v307: 0.0_f32,
        v308: 0_i64,
        v309: 0_i64,
        v31: 0_i64,
        v310: 0_i64,
        v311: 0_i64,
        v312: 0_u64,
        v313: 0_u64,
        v314: 0_i64,
        v315: 0_i32,
        v316: 0_i8,
        v317: 0_i64,
        v318: 0_i64,
        v319: 0.0_f64,
        v32: 0_i64,
        v320: 0_i128,
        v321: 0.0_f32,
        v322: 0_i64,
        v323: 0_i64,
        v324: 0_i64,
        v325: 0_i64,
        v326: 0_i64,
        v327: false,
        v328: 0_i64,
        v329: 0_i64,
        v33: 0_i64,
        v330: 0_u64,
        v331: 0_i64,
        v332: 0_i64,
        v333: 0_i64,
        v334: 0_i64,
        v335: 0_i64,
        v336: 0_i64,
        v337: 0_u64,
        v338: 0_i32,
        v339: 0_i32,
        v34: 0_u32,
        v340: 0_i64,
        v341: 0_i64,
        v342: 0_i32,
        v343: 0_i64,
        v344: 0_i64,
        v345: 0_i64,
        v346: 0_u32,
        v347: 0_i32,
        v348: 0_i32,
        v349: 0_i32,
        v35: 0_u32,
        v350: 0_u8,
        v351: 0_u64,
        v352: 0_i8,
        v353: 0_u32,
        v354: 0_i8,
        v355: 0_u32,
        v356: 0_i64,
        v357: 0_u64,
        v358: 0_i64,
        v359: 0_i8,
        v36: 0_i64,
        v360: 0_i128,
        v361: 0.0_f64,
        v362: 0.0_f64,
        v363: 0.0_f64,
        v364: 0_u64,
        v365: 0_u64,
        v366: 0_u64,
        v367: 0_i64,
        v368: 0_i64,
        v369: 0_u64,
        v37: 0_i64,
        v370: 0_i8,
        v371: 0_i8,
        v372: 0_i64,
        v373: 0_i32,
        v374: 0_i64,
        v375: 0_u64,
        v376: 0_i64,
        v377: 0_u64,
        v378: 0_i64,
        v379: 0.0_f64,
        v38: 0_i64,
        v380: 0_u64,
        v381: 0_i64,
        v382: 0_i64,
        v383: 0_i64,
        v384: 0_i64,
        v385: 0_i64,
        v386: 0_i64,
        v387: 0_i64,
        v388: 0_i64,
        v389: 0_u64,
        v39: 0_i64,
        v390: 0_i64,
        v391: 0_i64,
        v392: 0_i32,
        v393: 0_i64,
        v394: 0_i8,
        v395: 0_i64,
        v396: 0_i64,
        v397: 0_i64,
        v398: 0_i64,
        v399: 0_i64,
        v4: 0_i64,
        v40: 0_i8,
        v400: 0_i64,
        v401: 0_i64,
        v402: 0_u64,
        v403: 0_u64,
        v404: 0_i64,
        v405: 0_i32,
        v406: 0_i8,
        v407: 0_i64,
        v408: 0_i64,
        v409: 0_i64,
        v41: 0_i64,
        v410: 0_u128,
        v411: 0_u64,
        v412: 0_i64,
        v413: 0_i64,
        v414: 0_i64,
        v415: 0_i64,
        v416: 0_i64,
        v417: 0_u64,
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
        v428: 0_u64,
        v429: 0_u64,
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
        v45: 0_u8,
        v450: 0_i128,
        v451: 0_i64,
        v452: 0_i64,
        v453: 0_i64,
        v454: 0_i64,
        v455: 0_i64,
        v456: 0_i64,
        v457: 0_i64,
        v458: 0_u64,
        v459: 0_i64,
        v46: 0_u32,
        v460: 0_i64,
        v461: 0_i64,
        v462: 0_i64,
        v463: 0_i128,
        v464: 0_i64,
        v465: 0_i64,
        v466: 0_i64,
        v467: 0_i64,
        v468: 0_i64,
        v469: 0_u64,
        v47: 0_u32,
        v470: 0_i64,
        v471: 0_i64,
        v472: 0_i64,
        v473: 0_i128,
        v474: 0_i128,
        v475: 0_i128,
        v476: 0_i64,
        v477: false,
        v478: 0_i64,
        v479: 0_i64,
        v48: 0_i64,
        v480: 0_i64,
        v481: 0_i128,
        v482: 0_i64,
        v483: 0_i64,
        v484: 0_i64,
        v485: 0_i64,
        v486: 0_i64,
        v487: 0_i128,
        v488: 0_i64,
        v489: 0_i64,
        v49: 0_i64,
        v490: 0_i64,
        v491: 0_i64,
        v492: 0_i64,
        v493: 0_i64,
        v494: 0_i64,
        v495: 0_i64,
        v496: 0_i64,
        v497: 0_i64,
        v498: 0_i64,
        v499: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v500: 0_i64,
        v501: 0_i64,
        v502: 0_i64,
        v503: 0_i64,
        v504: false,
        v505: 0_i64,
        v506: 0_i64,
        v507: 0_i64,
        v508: 0_i128,
        v509: 0_i64,
        v51: 0_i64,
        v510: 0_i64,
        v511: 0_i64,
        v512: 0_i64,
        v513: 0_i128,
        v514: 0_i32,
        v515: 0_i64,
        v516: 0_i64,
        v517: 0_i64,
        v518: 0_i64,
        v519: 0_i32,
        v52: 0_i64,
        v520: 0_i64,
        v521: 0_i64,
        v522: 0_i64,
        v523: 0_i32,
        v524: 0_i64,
        v525: 0_i64,
        v526: 0_i64,
        v527: 0_i64,
        v528: 0_i64,
        v529: 0_i32,
        v53: 0_i64,
        v530: 0_i64,
        v531: 0_i64,
        v532: 0_i64,
        v533: 0_i64,
        v534: 0_u64,
        v535: 0_i64,
        v536: 0_i32,
        v537: 0_i32,
        v538: 0_i64,
        v539: 0_i64,
        v54: 0_i64,
        v540: 0_i64,
        v541: 0_i64,
        v542: 0_i64,
        v543: 0_i64,
        v544: 0_i64,
        v545: 0_i64,
        v546: 0_u64,
        v547: 0_i64,
        v548: 0_u64,
        v549: 0_u8,
        v55: 0_i64,
        v550: 0_u64,
        v551: 0_i64,
        v552: 0_i64,
        v553: 0_i64,
        v554: 0_i64,
        v555: 0_i64,
        v556: 0_i64,
        v557: 0_i64,
        v558: 0_u64,
        v559: 0_i8,
        v56: 0_i64,
        v560: 0_i128,
        v561: 0_i128,
        v562: 0_i64,
        v563: 0_i64,
        v564: 0_i64,
        v565: 0_i64,
        v566: 0_i64,
        v567: 0_i64,
        v568: 0_u64,
        v569: 0_i64,
        v57: 0_i128,
        v570: 0_u64,
        v571: 0_i64,
        v572: 0_i64,
        v573: 0_i64,
        v574: 0_i64,
        v575: 0_i64,
        v576: 0_u64,
        v577: 0_i64,
        v578: 0_i128,
        v579: 0_u64,
        v58: false,
        v580: 0_i128,
        v581: 0_i128,
        v582: 0_i128,
        v583: 0_i128,
        v584: 0_i128,
        v585: 0_i128,
        v586: 0_i128,
        v587: 0_i128,
        v588: 0_i128,
        v589: 0_i128,
        v59: 0_i64,
        v590: 0_i128,
        v591: 0_i128,
        v592: 0_i128,
        v593: 0_i128,
        v594: 0_i64,
        v595: 0_i128,
        v596: 0_i128,
        v597: 0_i128,
        v598: 0_i128,
        v599: 0_i128,
        v6: 0_i64,
        v60: 0_i64,
        v600: 0_i128,
        v601: 0_i128,
        v602: 0_i128,
        v603: 0_i32,
        v604: 0_i128,
        v605: 0_i128,
        v606: 0_i128,
        v607: 0_i128,
        v608: 0_i128,
        v609: 0_i128,
        v61: 0_i64,
        v610: 0_u64,
        v611: 0_i128,
        v612: 0_u64,
        v613: 0_i128,
        v614: 0_i128,
        v615: 0_i128,
        v616: 0_i128,
        v617: 0_i128,
        v618: 0_i128,
        v619: 0_i128,
        v62: 0_i64,
        v620: 0_i128,
        v621: 0_i128,
        v622: 0_i128,
        v623: 0_i128,
        v624: 0_i128,
        v625: 0_i128,
        v626: 0_i128,
        v627: 0_i128,
        v628: 0_i128,
        v629: 0_i128,
        v63: 0_i64,
        v630: 0_i128,
        v631: 0_i128,
        v632: 0_i128,
        v633: 0_i128,
        v634: 0_i128,
        v635: 0_i128,
        v636: 0_i128,
        v637: 0_i128,
        v638: 0_i128,
        v639: 0_i128,
        v64: 0_i64,
        v640: 0_u64,
        v641: 0_i128,
        v643: 0_u64,
        v644: 0_u64,
        v645: 0_u64,
        v646: 0_u64,
        v647: 0_i64,
        v648: 0_i64,
        v649: 0_i64,
        v65: 0_i64,
        v650: 0_u64,
        v651: 0_u64,
        v652: 0_u64,
        v653: 0_u64,
        v654: 0_u64,
        v655: 0_i64,
        v656: 0_i64,
        v657: 0_i64,
        v658: 0_u64,
        v659: 0_u64,
        v66: 0_i64,
        v660: 0.0_f64,
        v661: 0_i64,
        v662: 0_u64,
        v663: 0_i128,
        v664: 0_i64,
        v665: 0_i64,
        v666: 0_i128,
        v667: 0_i64,
        v668: 0_i64,
        v669: 0_i64,
        v67: 0_i64,
        v670: 0_i128,
        v671: 0_i128,
        v672: 0.0_f64,
        v673: 0.0_f64,
        v674: 0_i16,
        v675: 0_i8,
        v676: 0_i64,
        v677: 0_i64,
        v678: 0_i64,
        v679: 0_i128,
        v68: 0_i64,
        v680: 0_i64,
        v681: 0_i64,
        v682: 0_i64,
        v683: 0_i64,
        v684: 0_i64,
        v685: 0_u64,
        v686: 0_i128,
        v687: 0_i32,
        v688: 0_i8,
        v689: 0_i32,
        v69: 0_i64,
        v690: 0_i8,
        v691: 0_i64,
        v692: 0_i64,
        v693: 0_i64,
        v694: 0_i32,
        v695: 0_i16,
        v696: 0_i64,
        v697: 0_i64,
        v698: 0_i64,
        v699: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
        v700: 0_i64,
        v701: 0_i64,
        v702: 0_i64,
        v703: 0_i128,
        v704: 0_i64,
        v705: 0_i64,
        v706: 0_i64,
        v707: 0_i64,
        v708: 0_i64,
        v709: 0_i64,
        v71: 0_i64,
        v710: 0_i32,
        v711: 0_i128,
        v712: 0_i128,
        v713: 0_i128,
        v714: 0_i128,
        v715: 0_u64,
        v716: 0_u64,
        v717: 0_i64,
        v718: 0_i64,
        v719: 0_i64,
        v72: 0_i64,
        v720: 0_i64,
        v721: 0_i64,
        v722: 0_i64,
        v723: 0_i64,
        v724: 0_i64,
        v725: 0_i128,
        v726: 0_i64,
        v727: 0_i64,
        v728: 0_i128,
        v729: 0_i128,
        v73: 0_i64,
        v730: 0_i128,
        v731: 0_i128,
        v732: 0_i128,
        v733: 0_i64,
        v734: 0_i128,
        v735: 0_i128,
        v736: 0_i128,
        v737: 0_i128,
        v738: 0_i128,
        v739: 0_i64,
        v74: 0_i64,
        v742: 0_i128,
        v743: 0_i128,
        v744: 0_i64,
        v745: 0_i128,
        v746: 0_i64,
        v747: 0_i128,
        v748: 0_i64,
        v749: 0_i128,
        v75: 0_i64,
        v750: 0_i64,
        v751: 0_i128,
        v752: 0_i64,
        v753: 0_i128,
        v754: 0_i128,
        v755: 0_i128,
        v756: 0_i64,
        v758: 0_i64,
        v759: 0_i128,
        v76: 0_i64,
        v760: 0_i64,
        v761: 0_i128,
        v762: 0_i64,
        v763: 0_i128,
        v764: 0_i64,
        v765: 0_i128,
        v766: 0_i64,
        v767: 0_i128,
        v768: 0_i64,
        v769: 0_i128,
        v77: 0_i64,
        v770: 0_i64,
        v771: 0_i128,
        v772: 0_i64,
        v773: 0_i128,
        v774: 0_i128,
        v775: 0_i128,
        v776: 0_i64,
        v777: 0_i128,
        v778: 0_i64,
        v779: 0_i128,
        v78: 0_i64,
        v780: 0_i64,
        v781: 0_i128,
        v782: 0_i64,
        v783: 0_i128,
        v784: 0_i64,
        v785: 0_i128,
        v786: 0_i64,
        v787: 0_i128,
        v788: 0_i64,
        v789: 0_i128,
        v79: 0_i64,
        v790: 0_i64,
        v791: 0_i128,
        v792: 0_i64,
        v793: 0_i128,
        v794: 0_i64,
        v795: 0_i128,
        v796: 0_i128,
        v797: 0_i128,
        v798: 0_i128,
        v799: 0_i128,
        v8: 0_i64,
        v80: 0_i64,
        v800: 0_i128,
        v801: 0_i128,
        v802: 0_i128,
        v803: 0_i128,
        v804: 0_i128,
        v805: 0_u64,
        v806: 0_i64,
        v807: 0_u64,
        v808: 0_i64,
        v809: 0_i64,
        v81: 0_i64,
        v810: 0_i64,
        v811: 0_i64,
        v812: 0_i64,
        v813: 0_i64,
        v814: 0_i64,
        v815: 0_i64,
        v816: 0_i64,
        v817: 0_i64,
        v818: 0_u64,
        v819: 0_u64,
        v82: 0_i64,
        v820: 0_i64,
        v821: 0_i64,
        v822: 0_u64,
        v823: 0_i64,
        v824: 0_i64,
        v825: 0_u64,
        v826: 0_i64,
        v827: 0_i64,
        v828: 0_u64,
        v829: 0_i64,
        v83: 0_i64,
        v830: 0_i64,
        v831: 0_i64,
        v832: 0_u64,
        v833: 0_i64,
        v834: 0_i64,
        v835: 0_i64,
        v836: 0_i64,
        v837: 0_i64,
        v838: 0_i64,
        v839: 0_i64,
        v84: 0_i64,
        v840: 0_i64,
        v841: 0_i64,
        v842: 0_i128,
        v843: 0_u64,
        v844: 0_i128,
        v845: 0_i128,
        v846: 0_i128,
        v847: 0_i128,
        v848: 0_i128,
        v849: 0_i128,
        v85: 0_i64,
        v850: 0_i128,
        v851: 0_i128,
        v852: 0_i64,
        v853: 0_i64,
        v854: 0_i64,
        v856: 0_i64,
        v857: 0_i64,
        v858: 0_i128,
        v859: 0_i128,
        v86: 0_i64,
        v860: 0_i128,
        v861: 0_i128,
        v865: 0_i128,
        v866: 0_i64,
        v867: 0_i64,
        v868: 0_i128,
        v869: 0_i64,
        v87: 0_i64,
        v870: 0_i128,
        v871: 0_i64,
        v872: 0_i128,
        v873: 0_i64,
        v874: 0_i128,
        v875: 0_i64,
        v876: 0_i64,
        v877: 0_i64,
        v878: 0_i128,
        v879: 0_i64,
        v88: 0_i64,
        v880: 0_i64,
        v881: 0_i128,
        v882: 0_i64,
        v883: 0_i128,
        v884: 0_i64,
        v885: 0_i128,
        v886: 0_i64,
        v887: 0_i64,
        v888: 0_i128,
        v889: 0_i64,
        v89: 0_i64,
        v890: 0_i64,
        v891: 0_i64,
        v892: 0_i128,
        v893: 0_i128,
        v894: 0_i64,
        v895: 0_i64,
        v896: 0_i64,
        v897: 0_i64,
        v898: 0_i128,
        v9: 0_i64,
        v90: 0_i64,
        v900: 0_i128,
        v901: 0_i64,
        v902: 0_i64,
        v903: 0_i64,
        v904: 0_i128,
        v905: 0_i128,
        v906: 0_i128,
        v907: 0_i128,
        v908: 0_i128,
        v909: 0_i128,
        v91: 0_i64,
        v910: 0_i128,
        v911: 0_i128,
        v912: 0_i128,
        v913: 0_i128,
        v914: 0_i128,
        v915: 0_i128,
        v916: 0_i128,
        v917: 0_i128,
        v918: 0_i128,
        v919: 0_i128,
        v92: 0_i64,
        v920: 0_i128,
        v921: 0_i128,
        v922: 0_i128,
        v923: 0_i128,
        v924: 0_i128,
        v925: 0_i128,
        v927: 0_i128,
        v928: 0_i128,
        v929: 0_i128,
        v93: 0_i64,
        v930: 0_i128,
        v931: 0_i128,
        v932: 0_i128,
        v933: 0_i128,
        v934: 0_i128,
        v935: 0_i128,
        v936: 0_i128,
        v937: 0_i128,
        v938: 0_i128,
        v939: 0_i128,
        v94: 0_i64,
        v940: 0_i128,
        v942: 0_i128,
        v943: 0_i128,
        v944: 0_i128,
        v945: 0_i128,
        v946: 0_i128,
        v947: 0_i128,
        v948: 0_i128,
        v95: 0_i64,
        v950: 0_i128,
        v951: 0_i128,
        v952: 0_i128,
        v953: 0_i128,
        v954: 0_i128,
        v955: 0_i128,
        v956: 0_i128,
        v957: 0_i128,
        v958: 0_i128,
        v959: 0_i128,
        v96: 0_i64,
        v960: 0_i128,
        v961: 0_i64,
        v962: 0_i128,
        v963: 0_i128,
        v964: 0_i128,
        v965: 0_i128,
        v966: 0_i128,
        v967: 0_i128,
        v968: 0_i128,
        v969: 0_i128,
        v97: 0_i64,
        v970: 0_i128,
        v971: 0_i128,
        v972: 0_i128,
        v973: 0_i128,
        v975: 0_i128,
        v976: 0_i64,
        v977: 0_i64,
        v978: 0_i128,
        v979: 0_i64,
        v98: 0_i64,
        v980: 0_i64,
        v982: 0_i64,
        v983: 0_i128,
        v984: 0_i128,
        v985: 0_i128,
        v986: 0_i128,
        v987: 0_i128,
        v988: 0_i64,
        v989: 0_i64,
        v99: 0_i64,
        v990: 0_i64,
        v991: 0_i64,
        v992: 0_i64,
        v993: 0_i64,
        v994: 0_i128,
        v995: 0_i64,
        v996: 0_i128,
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
            0 => sub_5c6690_part0(&mut l, _pc),
            1 => sub_5c6690_part1(&mut l, _pc),
            2 => sub_5c6690_part2(&mut l, _pc),
            3 => sub_5c6690_part3(&mut l, _pc),
            4 => sub_5c6690_part4(&mut l, _pc),
            5 => sub_5c6690_part5(&mut l, _pc),
            6 => sub_5c6690_part6(&mut l, _pc),
            7 => sub_5c6690_part7(&mut l, _pc),
            8 => sub_5c6690_part8(&mut l, _pc),
            9 => sub_5c6690_part9(&mut l, _pc),
            10 => sub_5c6690_part10(&mut l, _pc),
            11 => sub_5c6690_part11(&mut l, _pc),
            12 => sub_5c6690_part12(&mut l, _pc),
            13 => sub_5c6690_part13(&mut l, _pc),
            14 => sub_5c6690_part14(&mut l, _pc),
            15 => sub_5c6690_part15(&mut l, _pc),
            16 => sub_5c6690_part16(&mut l, _pc),
            17 => sub_5c6690_part17(&mut l, _pc),
            18 => sub_5c6690_part18(&mut l, _pc),
            19 => sub_5c6690_part19(&mut l, _pc),
            20 => sub_5c6690_part20(&mut l, _pc),
            21 => sub_5c6690_part21(&mut l, _pc),
            22 => sub_5c6690_part22(&mut l, _pc),
            23 => sub_5c6690_part23(&mut l, _pc),
            24 => sub_5c6690_part24(&mut l, _pc),
            25 => sub_5c6690_part25(&mut l, _pc),
            26 => sub_5c6690_part26(&mut l, _pc),
            27 => sub_5c6690_part27(&mut l, _pc),
            28 => sub_5c6690_part28(&mut l, _pc),
            29 => sub_5c6690_part29(&mut l, _pc),
            30 => sub_5c6690_part30(&mut l, _pc),
            31 => sub_5c6690_part31(&mut l, _pc),
            32 => sub_5c6690_part32(&mut l, _pc),
            33 => sub_5c6690_part33(&mut l, _pc),
            34 => sub_5c6690_part34(&mut l, _pc),
            35 => sub_5c6690_part35(&mut l, _pc),
            36 => sub_5c6690_part36(&mut l, _pc),
            37 => sub_5c6690_part37(&mut l, _pc),
            38 => sub_5c6690_part38(&mut l, _pc),
            39 => sub_5c6690_part39(&mut l, _pc),
            40 => sub_5c6690_part40(&mut l, _pc),
            41 => sub_5c6690_part41(&mut l, _pc),
            42 => sub_5c6690_part42(&mut l, _pc),
            43 => sub_5c6690_part43(&mut l, _pc),
            44 => sub_5c6690_part44(&mut l, _pc),
            45 => sub_5c6690_part45(&mut l, _pc),
            46 => sub_5c6690_part46(&mut l, _pc),
            47 => sub_5c6690_part47(&mut l, _pc),
            48 => sub_5c6690_part48(&mut l, _pc),
            49 => sub_5c6690_part49(&mut l, _pc),
            50 => sub_5c6690_part50(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x7f3ae0 | source=crates/kr-app/src/play/mod.rs:617 | blocks=929 | chunks=24
#[allow(dead_code)]
struct Locals7F3AE0 {
    a1: i64,
    a2: i64,
    a3: f64,
    dest: i64,
    i: i64,
    ptr: i64,
    s: i64,
    si128: i128,
    size: u64,
    src: i64,
    v10: i64,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: u8,
    v107: i64,
    v108: i64,
    v109: i64,
    v11: i64,
    v110: i64,
    v111: i64,
    v112: i64,
    v113: i64,
    v114: i64,
    v115: i64,
    v116: i64,
    v117: i64,
    v118: i64,
    v119: i64,
    v12: f64,
    v120: i64,
    v121: i64,
    v122: i64,
    v123: i64,
    v124: i64,
    v125: i64,
    v126: i64,
    v127: i64,
    v128: i64,
    v129: i64,
    v13: i64,
    v130: i64,
    v131: i64,
    v132: i64,
    v133: i64,
    v134: i64,
    v135: i64,
    v136: i64,
    v137: i64,
    v138: i64,
    v139: i64,
    v14: i64,
    v140: i64,
    v141: i64,
    v142: i64,
    v143: i64,
    v144: i64,
    v145: i64,
    v146: i64,
    v147: i64,
    v148: i64,
    v149: i64,
    v15: i64,
    v150: i64,
    v151: f64,
    v152: i64,
    v153: i64,
    v154: i64,
    v155: i64,
    v156: u64,
    v157: i64,
    v158: i64,
    v159: i64,
    v16: i64,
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
    v174: i64,
    v175: i64,
    v176: i64,
    v177: i64,
    v178: i64,
    v179: i64,
    v18: i64,
    v180: i8,
    v181: f64,
    v182: f64,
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
    v194: i64,
    v195: i64,
    v196: u64,
    v197: i128,
    v198: f64,
    v199: i64,
    v20: i64,
    v200: i64,
    v201: i64,
    v202: i64,
    v203: i64,
    v204: i64,
    v205: u64,
    v206: i8,
    v207: i64,
    v208: i64,
    v209: f64,
    v21: i64,
    v210: i64,
    v211: f64,
    v212: bool,
    v213: i128,
    v214: i128,
    v215: i64,
    v216: i128,
    v217: i128,
    v218: i128,
    v219: i128,
    v22: i64,
    v220: i128,
    v221: i64,
    v222: i128,
    v223: f64,
    v224: i64,
    v225: i128,
    v226: u64,
    v227: f64,
    v228: u64,
    v229: i32,
    v23: i64,
    v230: i128,
    v231: u64,
    v232: u64,
    v233: i128,
    v234: i64,
    v235: bool,
    v236: i64,
    v237: i64,
    v238: bool,
    v239: u64,
    v24: i64,
    v240: i64,
    v241: i64,
    v242: i64,
    v243: u64,
    v244: i64,
    v245: i64,
    v246: u64,
    v247: u64,
    v248: i64,
    v249: i32,
    v25: f64,
    v250: i8,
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
    v260: u64,
    v261: u64,
    v262: i64,
    v263: i32,
    v264: i8,
    v265: i64,
    v266: i64,
    v267: i64,
    v268: i64,
    v269: i64,
    v27: f64,
    v270: i64,
    v271: i64,
    v272: i64,
    v273: i128,
    v274: i128,
    v275: i64,
    v276: f64,
    v277: i64,
    v278: i64,
    v279: f64,
    v28: u64,
    v280: i8,
    v281: i64,
    v282: i64,
    v283: i64,
    v284: i64,
    v285: i64,
    v286: u64,
    v287: u64,
    v288: i64,
    v289: i32,
    v29: i64,
    v290: i8,
    v291: i64,
    v292: i128,
    v293: i128,
    v294: i64,
    v295: i64,
    v296: u64,
    v297: bool,
    v298: i128,
    v299: i64,
    v3: i64,
    v30: u64,
    v300: i64,
    v301: i64,
    v302: i128,
    v303: i128,
    v304: i64,
    v305: i64,
    v306: i64,
    v307: i64,
    v308: i8,
    v309: i64,
    v31: u64,
    v310: i64,
    v311: i64,
    v312: i8,
    v313: u64,
    v314: i64,
    v315: f64,
    v316: u64,
    v317: u64,
    v318: u64,
    v319: i64,
    v32: u64,
    v320: u128,
    v321: i64,
    v322: i128,
    v323: i128,
    v324: i128,
    v325: i128,
    v326: i128,
    v327: i128,
    v328: i128,
    v329: i128,
    v33: u64,
    v330: i128,
    v331: i128,
    v332: i128,
    v333: i128,
    v334: i128,
    v335: i128,
    v336: i128,
    v337: i128,
    v338: i128,
    v339: i128,
    v34: u64,
    v340: i64,
    v341: i128,
    v342: i128,
    v344: f64,
    v345: i8,
    v346: bool,
    v347: i64,
    v348: u64,
    v349: i64,
    v35: u64,
    v350: i64,
    v351: i64,
    v352: i64,
    v353: i64,
    v354: i64,
    v355: i64,
    v356: i64,
    v357: i64,
    v358: i64,
    v359: i64,
    v36: i64,
    v360: f64,
    v361: i64,
    v362: i64,
    v363: i64,
    v365: f64,
    v366: i128,
    v367: i64,
    v368: i64,
    v369: i64,
    v37: u64,
    v370: i64,
    v371: f64,
    v372: u64,
    v373: i64,
    v374: i64,
    v375: i64,
    v376: i64,
    v378: i128,
    v379: i128,
    v38: u64,
    v380: i128,
    v381: i128,
    v382: i64,
    v383: i128,
    v384: i64,
    v385: i64,
    v387: i128,
    v388: i64,
    v39: i64,
    v390: i128,
    v391: i128,
    v392: i128,
    v393: i128,
    v394: i64,
    v395: i8,
    v396: i32,
    v397: i8,
    v398: i32,
    v399: i128,
    v4: i64,
    v40: u32,
    v400: i128,
    v401: i128,
    v402: i64,
    v403: i64,
    v404: i64,
    v405: i64,
    v406: i64,
    v407: i64,
    v408: i8,
    v409: i64,
    v41: i8,
    v411: i64,
    v412: i64,
    v413: u64,
    v414: i64,
    v415: i64,
    v416: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: u64,
    v46: u64,
    v47: u64,
    v48: u64,
    v49: u128,
    v5: i64,
    v50: i64,
    v51: i64,
    v52: u64,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: i64,
    v58: u64,
    v59: u64,
    v6: i64,
    v60: i64,
    v61: i64,
    v65: i64,
    v66: u64,
    v67: i64,
    v68: i64,
    v69: i64,
    v7: i64,
    v70: i64,
    v71: i64,
    v72: u64,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: i32,
    v78: i8,
    v79: i64,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: u32,
    v87: i64,
    v88: i64,
    v89: u64,
    v9: i64,
    v90: i8,
    v91: u64,
    v92: i128,
    v93: f64,
    v94: u64,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: i8,
    v99: i64,
    _ret: i64,
}

// split-helper 1/24 | addr=0x7f3ae0 | source=crates/kr-app/src/play/mod.rs:617 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7f3ae0_part0(l: &mut Locals7F3AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_208fc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_209230 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_834dc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8bdbe0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4a440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            // __m256i v377;
            // __m256i v389;
            let _ = (((l.v401 as i64).wrapping_add(1_i64)), 0_i64);
            l.v371 = ((l.a3 as i64) as f64);
            l.v3 = (l.a1.wrapping_add(83760_i64));
            l.v4 = (l.a1.wrapping_add(83768_i64));
            let _ = ((l.a1.wrapping_add(83760_i64)), 0_i64);
            return Some(if (l.v3 == 0_i64) { 1 } else { 2 });
        }
        1 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(2);
        }
        2 => {
            l.v5 = l.a1;
            l.v365 = (l.a2 as f64);
            return Some(if (_InterlockedCompareExchange8(&[(l.v4.wrapping_add(16_i64)), 1_i64, 0_i64]) == 0_i64) { 3 } else { 8 });
        }
        3 => {
            l.v6 = (l.v4.wrapping_add(24_i64));
            let _ = ((l.v4.wrapping_add(24_i64)), -1_i64);
            return Some(if (l.v6 != -1_i64) { 4 } else { 6 });
        }
        4 => {
            return Some(12);
        }
        5 => {
            return Some(6);
        }
        6 => {
            return Some(7);
        }
        7 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(8);
        }
        8 => {
            let _ = sub_209230(&[(l.v4.wrapping_add(16_i64))]);
            l.v6 = (l.v4.wrapping_add(24_i64));
            let _ = ((l.v4.wrapping_add(24_i64)), -1_i64);
            return Some(if (l.v6 == -1_i64) { 9 } else { 11 });
        }
        9 => {
            return Some(7);
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.src = l.v6;
            let _ = memcpy(&[l.dest, (l.v4.wrapping_add(32_i64)), 2056_i64]);
            return Some(if ((_InterlockedExchangeAdd8(&[(l.v4.wrapping_add(16_i64)), 255_i64]) & 2_i64) != 0_i64) { 13 } else { 14 });
        }
        13 => {
            let _ = sub_208fc0(&[(l.v4.wrapping_add(16_i64))]);
            return Some(14);
        }
        14 => {
            l.v369 = l.v3;
            l.v353 = l.v5;
            l.v376 = l.v4;
            return Some(if (l.src == 2_i64) { 15 } else { 31 });
        }
        15 => {
            let _ = ((l.v387 as i64), (l.dest.wrapping_add(2_i64)));
            let _ = (l.ptr, l.dest);
            return Some(if (0_i64 != 0_i64) { 16 } else { 21 });
        }
        16 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.ptr);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            l.v402 = 1_i64;
            l.v403 = 0_i64;
            l.v404 = 12_i64;
            l.v406 = 0_i64;
            l.v407 = 0_i64;
            let _ = ((l.v399 as i64), 0_i64);
            let _ = (((l.v399 as i64).wrapping_add(1_i64)), 0_i64);
            l.v400 = (12_i64 as i128);
            let _ = ((l.v401 as i64), 33671385_i64);
            let _ = (((l.v401 as i64).wrapping_add(1_i64)), 29_i64);
            l.v405 = 2710124363777_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 17 } else { 18 });
        }
        17 => {
            let _ = (0_i64, 0_i64);
            return Some(18);
        }
        18 => {
            l.v9 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 19 } else { 20 });
        }
        19 => {
            l.v9 = 0_i64;
            return Some(20);
        }
        20 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v9, (l.v399 as i64)]); 0_i64 });
            return Some(21);
        }
        21 => {
            l.v10 = malloc(&[22_i64]);
            return Some(if (l.v10 == 0_i64) { 22 } else { 24 });
        }
        22 => {
            return Some(533);
        }
        23 => {
            return Some(24);
        }
        24 => {
            let _ = qmemcpy(&[l.v10, ("Failed to load the map".as_ptr() as i64), 22_i64]);
            let _ = ((0_i64.wrapping_add(0_i64)), 22_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v10);
            let _ = ((0_i64.wrapping_add(2_i64)), 22_i64);
            l.v11 = malloc(&[3_i64]);
            return Some(if (l.v11 == 0_i64) { 25 } else { 27 });
        }
        25 => {
            return Some(534);
        }
        26 => {
            return Some(27);
        }
        27 => {
            let _ = ((l.v11.wrapping_add(2_i64)), 80_i64);
            let _ = (l.v11, 16717_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 3_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v11);
            let _ = ((0_i64.wrapping_add(2_i64)), 3_i64);
            let _ = ((l.v399 as i64), -2_i64);
            let _ = sub_834dc0(&[(l.v12 as i64)]);
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 28 } else { 29 });
        }
        28 => {
            let _ = free(&[(l.ptr.wrapping_add(1_i64))]);
            return Some(29);
        }
        29 => {
            return Some(35);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(if ((l.v5.wrapping_add(57432_i64)) != 0_i64) { 32 } else { 37 });
        }
        32 => {
            let _ = ((l.v5.wrapping_add(55488_i64)), 0_i64);
            let _ = ((l.v5.wrapping_add(57432_i64)), 0_i64);
            return Some(if ((l.v5.wrapping_add(56120_i64)) > 0_i64) { 33 } else { 34 });
        }
        33 => {
            let _ = free(&[(l.v5.wrapping_add(56128_i64))]);
            return Some(34);
        }
        34 => {
            let _ = ((l.v5.wrapping_add(56120_i64)), -1_i64);
            let _ = ((l.v5.wrapping_add(36439_i64)), 0_i64);
            return Some(35);
        }
        35 => {
            l.v345 = (1_i64 as i8);
            return Some(845);
        }
        36 => {
            return Some(37);
        }
        37 => {
            let _ = memcpy(&[(l.v399 as i64), l.src, 2064_i64]);
            let _ = sub_8bdbe0(&[l.v5, l.v3, (l.v399 as i64)]);
            l.v36 = sub_a4a440(&[(l.v5.wrapping_add(26120_i64)), 0_i64, 10_i64]);
            return Some(if (l.v36 != 0_i64) { 38 } else { 92 });
        }
        38 => {
            l.v37 = (l.v36 as u64);
            l.v38 = ((l.v5.wrapping_add(26232_i64)) as u64);
            return Some(if (l.v36 >= (l.v38 as i64)) { 39 } else { 41 });
        }
        39 => {
            return Some(536);
        }
        _ => None,
    }
}

// split-helper 2/24 | addr=0x7f3ae0 | source=crates/kr-app/src/play/mod.rs:617 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7f3ae0_part1(l: &mut Locals7F3AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_828b70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v39 = ((l.v5.wrapping_add(26224_i64)).wrapping_add((32_i64.wrapping_mul((l.v37 as i64)))));
            l.v40 = (l.v39 as u32);
            l.v41 = (4_i64 as i8);
            return Some(if ((l.v40 as i64) >= 6_i64) { 42 } else { 43 });
        }
        42 => {
            l.v41 = (((l.v40 as i64).wrapping_sub(6_i64)) as i8);
            return Some(43);
        }
        43 => {
            return Some(match (l.v41 as i64) {
                0_i64 => 45, /* unrecovered variant at 0x7f3ae0 */
                1_i64 => 47, /* unrecovered variant at 0x7f3ae0 */
                2_i64 => 52, /* unrecovered variant at 0x7f3ae0 */
                3_i64 => 57, /* unrecovered variant at 0x7f3ae0 */
                4_i64 => 65, /* unrecovered variant at 0x7f3ae0 */
                _ => 91, /* unrecovered default arm at 0x7f3ae0 */
            });
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(91);
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(if ((l.v39.wrapping_add(1_i64)) == 1_i64) { 48 } else { 50 });
        }
        48 => {
            return Some(60);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(91);
        }
        51 => {
            return Some(52);
        }
        52 => {
            return Some(if ((l.v39.wrapping_add(1_i64)) != ((0.0_f64).to_bits() as i64)) { 53 } else { 55 });
        }
        53 => {
            return Some(60);
        }
        54 => {
            return Some(55);
        }
        55 => {
            return Some(91);
        }
        56 => {
            return Some(57);
        }
        57 => {
            return Some(58);
        }
        58 => {
            return Some(if ((l.v39.wrapping_add(3_i64)) != 0_i64) { 59 } else { 63 });
        }
        59 => {
            return Some(60);
        }
        60 => {
            return Some(if ((l.v5.wrapping_add(25504_i64)) != 0_i64) { 61 } else { 62 });
        }
        61 => {
            let _ = sub_828b70(&[(l.v365 as i64), 0_i64, 1_i64, 0_i64]);
            return Some(62);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(91);
        }
        64 => {
            return Some(65);
        }
        65 => {
            return Some(match l.v39 {
                0_i64 => 67, /* unrecovered variant at 0x7f3ae0 */
                1_i64 => 69, /* unrecovered variant at 0x7f3ae0 */
                2_i64 => 74, /* unrecovered variant at 0x7f3ae0 */
                3_i64 => 85, /* unrecovered variant at 0x7f3ae0 */
                _ => 87, /* unrecovered default arm at 0x7f3ae0 */
            });
        }
        66 => {
            return Some(67);
        }
        67 => {
            return Some(93);
        }
        68 => {
            return Some(69);
        }
        69 => {
            return Some(if ((l.v39.wrapping_add(1_i64)) != 0_i64) { 70 } else { 72 });
        }
        70 => {
            return Some(60);
        }
        71 => {
            return Some(72);
        }
        72 => {
            return Some(89);
        }
        73 => {
            return Some(74);
        }
        74 => {
            l.v208 = (l.v39.wrapping_add(1_i64));
            return Some(if (l.v208 != 0_i64) { 75 } else { 79 });
        }
        75 => {
            return Some(if (l.v208 == 1_i64) { 76 } else { 77 });
        }
        76 => {
            l.v209 = ((l.v39.wrapping_add(2_i64)) as f64);
            return Some(78);
        }
        77 => {
            l.v209 = ((l.v39.wrapping_add(2_i64)) as f64);
            return Some(78);
        }
        78 => {
            return Some(80);
        }
        79 => {
            l.v213 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v39.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v209 = (((_mm_unpackhi_pd(&[(l.v213 as i64), (l.v213 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v213 as i64).wrapping_add(0_i64)))) as f64);
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/24 | addr=0x7f3ae0 | source=crates/kr-app/src/play/mod.rs:617 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7f3ae0_part2(l: &mut Locals7F3AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_8cb810 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8cba40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(if ((l.v209 as i64) != ((0.0_f64).to_bits() as i64)) { 81 } else { 83 });
        }
        81 => {
            return Some(60);
        }
        82 => {
            return Some(83);
        }
        83 => {
            return Some(89);
        }
        84 => {
            return Some(85);
        }
        85 => {
            return Some(58);
        }
        86 => {
            return Some(87);
        }
        87 => {
            return Some(60);
        }
        88 => {
            return Some(89);
        }
        89 => {
            return Some(91);
        }
        90 => {
            return Some(91);
        }
        91 => {
            return Some(92);
        }
        92 => {
            return Some(93);
        }
        93 => {
            let _ = ((l.v5.wrapping_add(55488_i64)), 0_i64);
            l.v42 = (0_i64.wrapping_add(l.v5));
            l.v43 = (l.v5.wrapping_add(83808_i64));
            let _ = ((l.v5.wrapping_add(83808_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v378 as i64), 0_i64);
            let _ = ((l.v380 as i64), l.v42);
            let _ = (((l.v380 as i64).wrapping_add(1_i64)), (l.v42.wrapping_add((48_i64.wrapping_mul(l.v43)))));
            let _ = ((l.v381 as i64), (l.v5.wrapping_add(83792_i64)));
            let _ = (((l.v381 as i64).wrapping_add(1_i64)), l.v43);
            l.v382 = 0_i64;
            let _ = sub_8cb810(&[l.v363, 0_i64]);
            return Some(if ((l.v363.wrapping_add(0_i64)) == -1_i64) { 94 } else { 99 });
        }
        94 => {
            let _ = sub_8cba40(&[0_i64]);
            l.v346 = (1_i64 != 0_i64);
            l.v355 = 0_i64;
            l.v50 = 0_i64;
            l.v51 = (l.v5.wrapping_add(83888_i64));
            return Some(if (l.v51 == 0_i64) { 95 } else { 97 });
        }
        95 => {
            return Some(152);
        }
        96 => {
            return Some(97);
        }
        97 => {
            return Some(137);
        }
        98 => {
            return Some(99);
        }
        99 => {
            l.v46 = (-3689348814741910323_i64 as u64);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 100 } else { 105 });
        }
        100 => {
            l.v47 = ((-3689348814741910323_i64.wrapping_mul((((0_i64.wrapping_add(3_i64)).wrapping_sub((0_i64.wrapping_add(1_i64)))).wrapping_shr((4_i64 as u32))))) as u64);
            return Some(if ((l.v378 as i64) != 0_i64) { 101 } else { 104 });
        }
        101 => {
            return Some(102);
        }
        102 => {
            l.v48 = ((-3689348814741910323_i64.wrapping_mul(((((l.v379 as i64).wrapping_add(1_i64)).wrapping_sub(((l.v378 as i64).wrapping_add(1_i64)))).wrapping_shr((4_i64 as u32))))) as u64);
            return Some(110);
        }
        103 => {
            return Some(104);
        }
        104 => {
            return Some(109);
        }
        105 => {
            l.v47 = (0_i64 as u64);
            return Some(if ((l.v378 as i64) != 0_i64) { 106 } else { 108 });
        }
        106 => {
            return Some(102);
        }
        107 => {
            return Some(108);
        }
        108 => {
            return Some(109);
        }
        109 => {
            l.v48 = (0_i64 as u64);
            return Some(110);
        }
        110 => {
            l.v52 = (((l.v47 as i64).wrapping_add((l.v48 as i64))) as u64);
            l.v53 = 3_i64;
            return Some(if ((l.v52 as i64) >= 4_i64) { 111 } else { 112 });
        }
        111 => {
            l.v53 = (l.v52 as i64);
            return Some(112);
        }
        112 => {
            return Some(if ((l.v52 as i64) > 384307168202282324_i64) { 113 } else { 115 });
        }
        113 => {
            return Some(812);
        }
        114 => {
            return Some(115);
        }
        115 => {
            l.v54 = (l.v53.wrapping_add(1_i64));
            l.v55 = malloc(&[(24_i64.wrapping_mul(l.v54))]);
            return Some(if (l.v55 == 0_i64) { 116 } else { 121 });
        }
        116 => {
            let _ = sub_16c973(&[8_i64, (24_i64.wrapping_mul(l.v54))]);
            return Some(117);
        }
        117 => {
            let _ = sub_16c973(&[1_i64, 9_i64]);
            return Some(118);
        }
        118 => {
            let _ = sub_16c973(&[1_i64, 10_i64]);
            return Some(119);
        }
        119 => {
            let _ = sub_16c973(&[1_i64, 17_i64]);
            return Some(333);
        }
        _ => None,
    }
}

// split-helper 4/24 | addr=0x7f3ae0 | source=crates/kr-app/src/play/mod.rs:617 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7f3ae0_part3(l: &mut Locals7F3AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8cb810 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8cba40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            l.v56 = l.v55;
            let _ = qmemcpy(&[l.v55, l.v363, 24_i64]);
            let _ = ((l.v366 as i64), l.v54);
            let _ = (((l.v366 as i64).wrapping_add(1_i64)), l.v55);
            l.v367 = 1_i64;
            l.v394 = l.v382;
            l.v393 = ((l.v381 as i64) as i128);
            l.v392 = ((l.v380 as i64) as i128);
            l.v391 = ((l.v379 as i64) as i128);
            l.v390 = ((l.v378 as i64) as i128);
            let _ = (0_i64, 0_i64);
            l.v50 = 1_i64;
            l.i = 0_i64;
            return Some(122);
        }
        122 => {
            return Some(if true { 123 } else { 135 });
        }
        123 => {
            let _ = sub_8cb810(&[l.ptr, 0_i64]);
            return Some(if ((l.ptr.wrapping_add(0_i64)) == -1_i64) { 125 } else { 127 });
        }
        124 => {
            l.i = (l.i as i64).wrapping_add(24_i64);
            return Some(122);
        }
        125 => {
            return Some(135);
        }
        126 => {
            return Some(127);
        }
        127 => {
            return Some(if (l.v50 == (l.v366 as i64)) { 128 } else { 134 });
        }
        128 => {
            l.v59 = (1_i64 as u64);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 129 } else { 130 });
        }
        129 => {
            l.v59 = (((-3689348814741910323_i64.wrapping_mul((((0_i64.wrapping_add(3_i64)).wrapping_sub((0_i64.wrapping_add(1_i64)))).wrapping_shr((4_i64 as u32))))).wrapping_add(1_i64)) as u64);
            return Some(130);
        }
        130 => {
            return Some(if ((l.v390 as i64) != 0_i64) { 131 } else { 132 });
        }
        131 => {
            l.v58 = ((-3689348814741910323_i64.wrapping_mul(((((l.v391 as i64).wrapping_add(1_i64)).wrapping_sub(((l.v390 as i64).wrapping_add(1_i64)))).wrapping_shr((4_i64 as u32))))) as u64);
            return Some(133);
        }
        132 => {
            l.v58 = (0_i64 as u64);
            return Some(133);
        }
        133 => {
            let _ = sub_18ae00(&[(l.v366 as i64), l.v50, ((l.v59 as i64).wrapping_add((l.v58 as i64))), 8_i64, 24_i64]);
            l.v56 = ((l.v366 as i64).wrapping_add(1_i64));
            return Some(134);
        }
        134 => {
            let _ = ((l.v56.wrapping_add((l.i.wrapping_add(40_i64)))), (l.v387 as i64));
            let _ = ((l.v56.wrapping_add((l.i.wrapping_add(24_i64)))), l.ptr);
            l.v367 = 0_i64;
            return Some(122);
        }
        135 => {
            let _ = sub_8cba40(&[0_i64]);
            l.v355 = ((l.v366 as i64).wrapping_add(1_i64));
            l.v346 = ((if ((l.v366 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v5 = l.v353;
            l.v51 = (l.v353.wrapping_add(83888_i64));
            return Some(if (l.v51 != 0_i64) { 136 } else { 151 });
        }
        136 => {
            return Some(137);
        }
        137 => {
            l.v60 = (l.v5.wrapping_add(83864_i64));
            l.v61 = (l.v60.wrapping_add(1_i64));
            let _ = (0_i64, (!_mm_movemask_epi8(&[_mm_load_si128(&[l.v60])])));
            let _ = ((l.s.wrapping_add(0_i64)), l.v60);
            return Some(138);
        }
        138 => {
            return Some(139);
        }
        139 => {
            return Some(if (0_i64 == 0_i64) { 140 } else { 142 });
        }
        140 => {
            l.si128 = (_mm_load_si128(&[l.v61]) as i128);
            l.v60 = (l.v60 as i64).wrapping_sub(32_i64);
            l.v61 = (l.v61 as i64).wrapping_add(1_i64) as i64;
            let _ = (0_i64, _mm_movemask_epi8(&[(l.si128 as i64)]));
            return Some(139);
        }
        141 => {
            let _ = (((0_i64 as u16) as i64), (!0_i64));
            return Some(139);
        }
        142 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v65 = (l.v60.wrapping_sub((32_i64.wrapping_mul(0_i64))));
            return Some(if ((l.v65.wrapping_sub(3_i64)) != 0_i64) { 143 } else { 144 });
        }
        143 => {
            let _ = free(&[(l.v65.wrapping_sub(2_i64))]);
            return Some(144);
        }
        144 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            l.v51 = (l.v51 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v51 != 0_i64) { 138 } else { 145 });
        }
        145 => {
            l.v5 = l.v353;
            l.v66 = ((0_i64.wrapping_add(l.v353)) as u64);
            return Some(if ((l.v66 as i64) != 0_i64) { 146 } else { 149 });
        }
        146 => {
            let _ = memset(&[(l.s.wrapping_add(0_i64)), 255_i64, ((l.v66 as i64).wrapping_add(17_i64))]);
            let _ = ((l.v49 as i64), ((((l.v66 as i64).wrapping_add(1_i64)) & -8_i64).wrapping_sub((((l.v66 as i64).wrapping_add(1_i64)).wrapping_shr((3_i64 as u32))))));
            return Some(if ((l.v66 as i64) < 8_i64) { 147 } else { 148 });
        }
        147 => {
            let _ = ((l.v49 as i64), (l.v66 as i64));
            return Some(148);
        }
        148 => {
            return Some(150);
        }
        149 => {
            let _ = ((l.v49 as i64), 0_i64);
            return Some(150);
        }
        150 => {
            let _ = ((l.v353.wrapping_add(83888_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(83880_i64)), (l.v49 as i64));
            return Some(151);
        }
        151 => {
            return Some(152);
        }
        152 => {
            let _ = ((l.s.wrapping_add(0_i64)), (0_i64.wrapping_add(l.v5)));
            return Some(if ((0_i64.wrapping_add(l.v5)) == -1_i64) { 153 } else { 163 });
        }
        153 => {
            return Some(if (l.v50 != 0_i64) { 154 } else { 159 });
        }
        154 => {
            l.v85 = (l.v355.wrapping_add(1_i64));
            return Some(155);
        }
        155 => {
            return Some(if ((l.v85.wrapping_sub(1_i64)) != 0_i64) { 156 } else { 157 });
        }
        156 => {
            return Some(157);
        }
        157 => {
            l.v85 = (l.v85 as i64).wrapping_add(3_i64);
            l.v50 = (l.v50 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v50 != 0_i64) { 155 } else { 158 });
        }
        158 => {
            return Some(159);
        }
        159 => {
            return Some(if (!((l.v346 as i64) != 0_i64)) { 160 } else { 162 });
        }
        _ => None,
    }
}

// split-helper 5/24 | addr=0x7f3ae0 | source=crates/kr-app/src/play/mod.rs:617 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7f3ae0_part4(l: &mut Locals7F3AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_79bdf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9c8100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(180);
        }
        161 => {
            return Some(162);
        }
        162 => {
            return Some(182);
        }
        163 => {
            l.v67 = l.v355;
            l.v68 = (l.v355.wrapping_add((3_i64.wrapping_mul(l.v50))));
            return Some(if (l.v50 != 0_i64) { 164 } else { 172 });
        }
        164 => {
            l.v69 = (l.v355.wrapping_add(3_i64));
            return Some(165);
        }
        165 => {
            l.v67 = l.v69;
            l.v70 = (l.v69.wrapping_sub(3_i64));
            return Some(if (l.v70 == -1_i64) { 166 } else { 168 });
        }
        166 => {
            return Some(171);
        }
        167 => {
            return Some(168);
        }
        168 => {
            l.v71 = (l.v69.wrapping_sub(2_i64));
            let _ = sub_9c8100(&[(l.s.wrapping_add(0_i64)), l.v71, (l.v69.wrapping_sub(1_i64))]);
            return Some(if (l.v70 != 0_i64) { 169 } else { 170 });
        }
        169 => {
            let _ = free(&[l.v71]);
            return Some(170);
        }
        170 => {
            l.v69 = (l.v67.wrapping_add(3_i64));
            return Some(if (l.v67 != l.v68) { 165 } else { 171 });
        }
        171 => {
            return Some(172);
        }
        172 => {
            l.v49 = ((-6148914691236517205_i64.wrapping_mul((l.v68.wrapping_sub(l.v67)))) as u128);
            return Some(if (l.v68 != l.v67) { 173 } else { 178 });
        }
        173 => {
            l.v72 = (({ let _d = 0_i64; if _d == 0 { 0_i64 } else { (l.v68.wrapping_sub(l.v67)).wrapping_div(_d) } }) as u64);
            l.v73 = (l.v67.wrapping_add(1_i64));
            return Some(174);
        }
        174 => {
            return Some(if ((l.v73.wrapping_sub(1_i64)) != 0_i64) { 175 } else { 176 });
        }
        175 => {
            return Some(176);
        }
        176 => {
            l.v73 = (l.v73 as i64).wrapping_add(3_i64);
            l.v72 = (l.v72 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v72 as i64) != 0_i64) { 174 } else { 177 });
        }
        177 => {
            return Some(178);
        }
        178 => {
            l.v5 = l.v353;
            return Some(if (!((l.v346 as i64) != 0_i64)) { 179 } else { 181 });
        }
        179 => {
            return Some(180);
        }
        180 => {
            let _ = free(&[l.v355]);
            return Some(181);
        }
        181 => {
            return Some(182);
        }
        182 => {
            let _ = ((l.v5.wrapping_add(57425_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v5.wrapping_add(55592_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v5.wrapping_add(55584_i64)));
            let _ = qmemcpy(&[0_i64, (l.v5.wrapping_add(55496_i64)), 24_i64]);
            l.v74 = (l.v5.wrapping_add(55528_i64));
            l.v75 = (l.v5.wrapping_add(55536_i64));
            return Some(if (l.v75 != 0_i64) { 183 } else { 188 });
        }
        183 => {
            l.v76 = (l.v74.wrapping_add(1_i64));
            return Some(184);
        }
        184 => {
            return Some(if ((l.v76.wrapping_sub(1_i64)) != 0_i64) { 185 } else { 186 });
        }
        185 => {
            return Some(186);
        }
        186 => {
            l.v76 = (l.v76 as i64).wrapping_add(5_i64);
            l.v75 = (l.v75 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v75 != 0_i64) { 184 } else { 187 });
        }
        187 => {
            return Some(188);
        }
        188 => {
            return Some(if ((l.v353.wrapping_add(55520_i64)) != 0_i64) { 189 } else { 190 });
        }
        189 => {
            let _ = free(&[l.v74]);
            return Some(190);
        }
        190 => {
            return Some(if ((l.v353.wrapping_add(55544_i64)) != 0_i64) { 191 } else { 192 });
        }
        191 => {
            let _ = free(&[(l.v353.wrapping_add(55552_i64))]);
            return Some(192);
        }
        192 => {
            let _ = ((l.v353.wrapping_add(55520_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(55528_i64)), 8_i64);
            let _ = ((l.v353.wrapping_add(55536_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(55552_i64)), 8_i64);
            let _ = ((l.v353.wrapping_add(55560_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(55592_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v353.wrapping_add(55584_i64)), (0_i64.wrapping_add(0_i64)));
            let _ = qmemcpy(&[(l.v353.wrapping_add(55496_i64)), 0_i64, 24_i64]);
            let _ = sub_79bdf0(&[0_i64, (l.v399 as i64), ((l.v49 as i64).wrapping_add(1_i64))]);
            l.v77 = ((l.v398 as i64) as i32);
            l.v78 = (((l.v397 as i64) & (if ((l.v398 as i64) != 0_i64) { 1_i64 } else { 0_i64 })) as i8);
            return Some(if ((l.v78 as i64) == 0_i64) { 193 } else { 194 });
        }
        193 => {
            l.v77 = ((l.v396 as i64) as i32);
            return Some(194);
        }
        194 => {
            l.v79 = 1_i64;
            return Some(if ((l.v396 as i64) != 0_i64) { 195 } else { 196 });
        }
        195 => {
            l.v79 = (l.v77 as i64);
            return Some(196);
        }
        196 => {
            return Some(if (((l.v395 as i64) & 1_i64) == 0_i64) { 197 } else { 198 });
        }
        197 => {
            l.v79 = 1_i64;
            return Some(198);
        }
        198 => {
            return Some(if ((l.v78 as i64) != 0_i64) { 199 } else { 200 });
        }
        199 => {
            l.v79 = (l.v77 as i64);
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/24 | addr=0x7f3ae0 | source=crates/kr-app/src/play/mod.rs:617 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7f3ae0_part5(l: &mut Locals7F3AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_846980 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_848bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7cca0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a53 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab653 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) > 0_i64) { 201 } else { 202 });
        }
        201 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(202);
        }
        202 => {
            let _ = ((0_i64.wrapping_add(3_i64)), l.v79);
            l.v390 = ((((((l.v390 as i64) >> 8) << 8) | (((l.v78 as i64) as u8) as i64))) as i128);
            let _ = (0_i64, 9_i64);
            let _ = sub_846980(&[l.v353, 0_i64]);
            let _ = sub_848bb0(&[0_i64]);
            l.v82 = (l.v353.wrapping_add(24848_i64));
            l.v83 = l.v369;
            return Some(if (l.v82 != -1_i64) { 203 } else { 207 });
        }
        203 => {
            return Some(if (l.v82 != 0_i64) { 204 } else { 205 });
        }
        204 => {
            l.v84 = (l.v353.wrapping_add(24856_i64));
            let _ = ((0_i64.wrapping_add(0_i64)), 1_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v82);
            let _ = free(&[l.v84]);
            return Some(206);
        }
        205 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            return Some(206);
        }
        206 => {
            let _ = ((l.v353.wrapping_add(24848_i64)), -1_i64);
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v353.wrapping_add(24952_i64))]); 0_i64 });
            return Some(207);
        }
        207 => {
            l.v86 = ((l.v353.wrapping_add(24736_i64)) as u32);
            return Some(if (((l.v86 as i64) != 255_i64) && ((l.v86 as i64) >= 3_i64)) { 208 } else { 215 });
        }
        208 => {
            return Some(if ((l.v86 as i64) == 3_i64) { 209 } else { 210 });
        }
        209 => {
            let _ = sub_3f795d(&[(l.v353.wrapping_add(24744_i64)), (l.v353.wrapping_add(24752_i64))]);
            return Some(214);
        }
        210 => {
            l.v87 = (l.v353.wrapping_add(24744_i64));
            return Some(if ((l.v86 as i64) == 4_i64) { 211 } else { 212 });
        }
        211 => {
            let _ = sub_cd6a53(&[l.v87]);
            return Some(213);
        }
        212 => {
            let _ = sub_eab653(&[l.v87]);
            return Some(213);
        }
        213 => {
            return Some(214);
        }
        214 => {
            return Some(215);
        }
        215 => {
            let _ = ((l.v353.wrapping_add(24736_i64)), -1_i64);
            l.v88 = sub_b7cca0(&[(l.v83.wrapping_add(824_i64)), 0_i64, 9_i64, l.v80, l.v81]);
            return Some(if (l.v88 != 0_i64) { 216 } else { 245 });
        }
        216 => {
            l.v89 = (5_i64 as u64);
            return Some(if ((l.v88 ^ -9223372036854775808_i64) < 10_i64) { 217 } else { 218 });
        }
        217 => {
            l.v89 = ((l.v88 ^ -9223372036854775808_i64) as u64);
            return Some(218);
        }
        218 => {
            return Some(match (l.v89 as i64) {
                0_i64 => 220, /* unrecovered variant at 0x7f3ae0 */
                _ => 242, /* unrecovered default arm at 0x7f3ae0 */
            });
        }
        219 => {
            return Some(220);
        }
        220 => {
            return Some(246);
        }
        221 => {
            return Some(222);
        }
        222 => {
            l.v90 = ((l.v88.wrapping_add(8_i64)) as i8);
            return Some(244);
        }
        223 => {
            return Some(224);
        }
        224 => {
            l.v91 = ((l.v88.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v88.wrapping_add(8_i64)) != 0_i64) { 225 } else { 226 });
        }
        225 => {
            l.v93 = ((l.v91 as i64) as f64);
            return Some(227);
        }
        226 => {
            l.v92 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v91 as i64), 0_i64]), 0_i64]) as i128);
            l.v93 = (((_mm_unpackhi_pd(&[(l.v92 as i64), (l.v92 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v92 as i64).wrapping_add(0_i64)))) as f64);
            return Some(227);
        }
        227 => {
            l.v90 = ((if ((l.v93 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as i8);
            return Some(244);
        }
        228 => {
            return Some(229);
        }
        229 => {
            return Some(if ((l.v88.wrapping_add(8_i64)) == ((0.0_f64).to_bits() as i64)) { 230 } else { 232 });
        }
        230 => {
            return Some(246);
        }
        231 => {
            return Some(232);
        }
        232 => {
            return Some(238);
        }
        233 => {
            return Some(234);
        }
        234 => {
            return Some(if ((l.v88.wrapping_add(8_i64)) == ((0.0_f64).to_bits() as i64)) { 235 } else { 237 });
        }
        235 => {
            return Some(246);
        }
        236 => {
            return Some(237);
        }
        237 => {
            return Some(238);
        }
        238 => {
            l.v90 = (1_i64 as i8);
            return Some(244);
        }
        239 => {
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/24 | addr=0x7f3ae0 | source=crates/kr-app/src/play/mod.rs:617 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7f3ae0_part6(l: &mut Locals7F3AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a9c050 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a9c450 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a9ebd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f1725e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            l.v90 = ((if ((l.v88.wrapping_add(((8_i64.wrapping_mul((if (l.v88 == -1_i64) { 1_i64 } else { 0_i64 }))).wrapping_add(16_i64)))) != 0_i64) { 1_i64 } else { 0_i64 }) as i8);
            return Some(244);
        }
        241 => {
            return Some(242);
        }
        242 => {
            l.v90 = (1_i64 as i8);
            return Some(244);
        }
        243 => {
            return Some(244);
        }
        244 => {
            return Some(247);
        }
        245 => {
            return Some(246);
        }
        246 => {
            l.v90 = (0_i64 as i8);
            return Some(247);
        }
        247 => {
            let _ = ((l.v353.wrapping_add(24788_i64)), (l.v90 as i64));
            return Some(if ((l.v353.wrapping_add(57440_i64)) == 2_i64) { 248 } else { 249 });
        }
        248 => {
            let _ = sub_f1725e(&[(l.v353.wrapping_add(19888_i64)), 0_i64, 11_i64]);
            return Some(249);
        }
        249 => {
            l.v375 = (l.v353.wrapping_add(19888_i64));
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[(l.v353.wrapping_add(48_i64))]), 0_i64])]) != 65535_i64) { 250 } else { 251 });
        }
        250 => {
            let _ = ((l.v353.wrapping_add(6320_i64)), 1065353216_i64);
            return Some(251);
        }
        251 => {
            let _ = sub_a9c050(&[(l.v353.wrapping_add(26296_i64))]);
            let _ = sub_a9c450(&[(l.v353.wrapping_add(26296_i64)), (l.v353.wrapping_add(42528_i64)), 0_i64]);
            let _ = ((l.v353.wrapping_add(36439_i64)), 0_i64);
            return Some(if ((l.v353.wrapping_add(35288_i64)) != 0_i64) { 252 } else { 253 });
        }
        252 => {
            let _ = ((l.v353.wrapping_add(35288_i64)), 0_i64);
            return Some(253);
        }
        253 => {
            let _ = ((l.v353.wrapping_add(35280_i64)), 0_i64);
            l.v97 = (l.v353.wrapping_add(42544_i64));
            l.v98 = ((l.v97.wrapping_add(1876_i64)) as i8);
            let _ = ((l.v353.wrapping_add(36438_i64)), (l.v98 as i64));
            return Some(if ((l.v98 as i64) != 0_i64) { 254 } else { 255 });
        }
        254 => {
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 8_i64);
            let _ = sub_a9ebd0(&[(l.v353.wrapping_add(26296_i64)), 0_i64, 10_i64, 0_i64]);
            return Some(255);
        }
        255 => {
            l.v99 = (l.v353.wrapping_add(31336_i64));
            l.v100 = (l.v353.wrapping_add(31344_i64));
            let _ = ((l.v353.wrapping_add(31344_i64)), 0_i64);
            return Some(if (l.v100 != 0_i64) { 256 } else { 265 });
        }
        256 => {
            l.v101 = (l.v99.wrapping_add(56_i64));
            return Some(257);
        }
        257 => {
            return Some(if ((l.v101.wrapping_sub(4_i64)) > 0_i64) { 258 } else { 259 });
        }
        258 => {
            let _ = free(&[(l.v101.wrapping_sub(3_i64))]);
            return Some(259);
        }
        259 => {
            return Some(if ((l.v101.wrapping_sub(1_i64)) > 0_i64) { 260 } else { 261 });
        }
        260 => {
            return Some(261);
        }
        261 => {
            return Some(if ((l.v101.wrapping_sub(7_i64)) != 0_i64) { 262 } else { 263 });
        }
        262 => {
            let _ = free(&[(l.v101.wrapping_sub(6_i64))]);
            return Some(263);
        }
        263 => {
            l.v101 = (l.v101 as i64).wrapping_add(20_i64);
            l.v100 = (l.v100 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v100 != 0_i64) { 257 } else { 264 });
        }
        264 => {
            return Some(265);
        }
        265 => {
            l.v102 = (l.v353.wrapping_add(31360_i64));
            l.v103 = (l.v353.wrapping_add(31368_i64));
            let _ = ((l.v353.wrapping_add(31368_i64)), 0_i64);
            return Some(if (l.v103 != 0_i64) { 266 } else { 271 });
        }
        266 => {
            l.v104 = (l.v102.wrapping_add(8_i64));
            return Some(267);
        }
        267 => {
            return Some(if ((l.v104.wrapping_sub(1_i64)) != 0_i64) { 268 } else { 269 });
        }
        268 => {
            return Some(269);
        }
        269 => {
            l.v104 = (l.v104 as i64).wrapping_add(21_i64);
            l.v103 = (l.v103 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v103 != 0_i64) { 267 } else { 270 });
        }
        270 => {
            return Some(271);
        }
        271 => {
            l.v105 = l.v353;
            let _ = ((l.v353.wrapping_add(31224_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(32209_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(32032_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(32048_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(32072_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(32088_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(32200_i64)), 2_i64);
            let _ = ((l.v353.wrapping_add(32064_i64)), 4621819117588971520_i64);
            let _ = ((l.v353.wrapping_add(31968_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(31784_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(31816_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(31824_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(31856_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(33605_i64)), (l.v97.wrapping_add(1817_i64)));
            let _ = ((l.v353.wrapping_add(33584_i64)), 0_i64);
            l.v106 = ((l.v97.wrapping_add(1816_i64)) as u8);
            let _ = ((l.v353.wrapping_add(32208_i64)), (l.v106 as i64));
            let _ = ((l.v353.wrapping_add(36184_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(35464_i64)), (l.v106 as i64));
            let _ = ((l.v353.wrapping_add(35392_i64)), (l.v353.wrapping_add(43624_i64)));
            let _ = ((l.v353.wrapping_add(35432_i64)), ((l.v353.wrapping_add(42368_i64)).wrapping_mul((((60.0_f64).to_bits() as i64).wrapping_mul(((1000.0_f64).to_bits() as i64))))));
            let _ = ((l.v353.wrapping_add(33608_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(33624_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(33640_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(33944_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(31080_i64)), 0_i64);
            return Some(if ((l.v97.wrapping_add(1869_i64)) != 0_i64) { 272 } else { 309 });
        }
        272 => {
            l.v94 = (((l.v353.wrapping_add(43328_i64)) ^ -9223372036854775808_i64) as u64);
            l.v95 = 5_i64;
            return Some(if ((l.v94 as i64) < 10_i64) { 273 } else { 274 });
        }
        273 => {
            l.v95 = ((l.v353.wrapping_add(43328_i64)) ^ -9223372036854775808_i64);
            return Some(274);
        }
        274 => {
            return Some(match l.v95 {
                0_i64 => 276, /* unrecovered variant at 0x7f3ae0 */
                1_i64 => 278, /* unrecovered variant at 0x7f3ae0 */
                2_i64 => 283, /* unrecovered variant at 0x7f3ae0 */
                3_i64 => 291, /* unrecovered variant at 0x7f3ae0 */
                4_i64 => 296, /* unrecovered variant at 0x7f3ae0 */
                5_i64 => 301, /* unrecovered variant at 0x7f3ae0 */
                _ => 306, /* unrecovered default arm at 0x7f3ae0 */
            });
        }
        275 => {
            return Some(276);
        }
        276 => {
            return Some(303);
        }
        277 => {
            return Some(278);
        }
        278 => {
            return Some(if ((l.v353.wrapping_add(43336_i64)) == 0_i64) { 279 } else { 281 });
        }
        279 => {
            return Some(303);
        }
        _ => None,
    }
}

// split-helper 8/24 | addr=0x7f3ae0 | source=crates/kr-app/src/play/mod.rs:617 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7f3ae0_part7(l: &mut Locals7F3AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a59070 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a9d000 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_aeebe0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(281);
        }
        281 => {
            return Some(308);
        }
        282 => {
            return Some(283);
        }
        283 => {
            l.v196 = ((l.v353.wrapping_add(43344_i64)) as u64);
            return Some(if ((l.v353.wrapping_add(43336_i64)) != 0_i64) { 284 } else { 285 });
        }
        284 => {
            l.v198 = ((l.v196 as i64) as f64);
            return Some(286);
        }
        285 => {
            l.v197 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v196 as i64), 0_i64]), 0_i64]) as i128);
            l.v198 = (((_mm_unpackhi_pd(&[(l.v197 as i64), (l.v197 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v197 as i64).wrapping_add(0_i64)))) as f64);
            return Some(286);
        }
        286 => {
            return Some(if ((l.v198 as i64) == ((0.0_f64).to_bits() as i64)) { 287 } else { 289 });
        }
        287 => {
            return Some(303);
        }
        288 => {
            return Some(289);
        }
        289 => {
            return Some(308);
        }
        290 => {
            return Some(291);
        }
        291 => {
            return Some(if ((l.v353.wrapping_add(43336_i64)) == ((0.0_f64).to_bits() as i64)) { 292 } else { 294 });
        }
        292 => {
            return Some(303);
        }
        293 => {
            return Some(294);
        }
        294 => {
            return Some(308);
        }
        295 => {
            return Some(296);
        }
        296 => {
            return Some(if ((l.v353.wrapping_add(43336_i64)) == ((0.0_f64).to_bits() as i64)) { 297 } else { 299 });
        }
        297 => {
            return Some(303);
        }
        298 => {
            return Some(299);
        }
        299 => {
            return Some(308);
        }
        300 => {
            return Some(301);
        }
        301 => {
            l.v95 = (if ((l.v353.wrapping_add(43328_i64)) == -1_i64) { 1_i64 } else { 0_i64 });
            return Some(if ((l.v353.wrapping_add(((8_i64.wrapping_mul(l.v95)).wrapping_add(43344_i64)))) == 0_i64) { 302 } else { 304 });
        }
        302 => {
            return Some(303);
        }
        303 => {
            let _ = sub_a59070(&[0_i64, 0_i64, 13_i64, 8_i64, 0_i64]);
            let _ = ((0_i64.wrapping_add(0_i64)), -1_i64);
            let _ = sub_a9d000(&[(l.v353.wrapping_add(26296_i64)), (l.v106 as i64), 0_i64, 0_i64, 0_i64, 0_i64, ((0.0_f64).to_bits() as i64), ((2.0_f64).to_bits() as i64)]);
            return Some(304);
        }
        304 => {
            return Some(308);
        }
        305 => {
            return Some(306);
        }
        306 => {
            return Some(308);
        }
        307 => {
            return Some(308);
        }
        308 => {
            return Some(309);
        }
        309 => {
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v353.wrapping_add(36224_i64))]); 0_i64 });
            let _ = ((l.v353.wrapping_add(36442_i64)), 1_i64);
            return Some(if (l.v414 == -1_i64) { 310 } else { 314 });
        }
        310 => {
            let _ = ((l.v366 as i64), 0_i64);
            let _ = (((l.v366 as i64).wrapping_add(1_i64)), 8_i64);
            l.v367 = 0_i64;
            l.v107 = (0_i64.wrapping_add(l.v353));
            l.v212 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v212 as i64) != 0_i64) { 311 } else { 313 });
        }
        311 => {
            return Some(347);
        }
        312 => {
            return Some(313);
        }
        313 => {
            return Some(318);
        }
        314 => {
            let _ = sub_aeebe0(&[(l.v366 as i64), l.v415, l.v416]);
            l.v107 = (0_i64.wrapping_add(l.v353));
            l.v212 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v212 as i64) != 0_i64) { 315 } else { 317 });
        }
        315 => {
            return Some(347);
        }
        316 => {
            return Some(317);
        }
        317 => {
            return Some(318);
        }
        318 => {
            l.v384 = l.v107;
            return Some(if ((l.v353.wrapping_add(57440_i64)) != 2_i64) { 319 } else { 356 });
        }
        319 => {
            l.v108 = ((l.v366 as i64).wrapping_add(1_i64));
            l.v109 = (160_i64.wrapping_mul(l.v367));
            l.v46 = ((((l.v366 as i64).wrapping_add(1_i64)).wrapping_add((160_i64.wrapping_mul(l.v367)))) as u64);
            l.v110 = 0_i64;
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/24 | addr=0x7f3ae0 | source=crates/kr-app/src/play/mod.rs:617 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7f3ae0_part8(l: &mut Locals7F3AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_635d40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_635ff0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6360a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_636130 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(if (l.v109 == 0_i64) { 321 } else { 323 });
        }
        321 => {
            return Some(326);
        }
        322 => {
            return Some(323);
        }
        323 => {
            l.v111 = l.v108;
            l.v95 = l.v110;
            l.v108 = (l.v108 as i64).wrapping_add(160_i64);
            l.v110 = (l.v110 as i64).wrapping_add(1_i64) as i64;
            l.v109 = (l.v109 as i64).wrapping_sub(160_i64);
            return Some(if ((l.v111.wrapping_add(72_i64)) != ((3.0_f64).to_bits() as i64)) { 320 } else { 324 });
        }
        324 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), l.v95);
            let _ = ((0_i64.wrapping_add(0_i64)), l.ptr);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_635d40(&[(0_i64.wrapping_add(3_i64)), l.v111]);
            l.v112 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 325 } else { 331 });
        }
        325 => {
            return Some(326);
        }
        326 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 8_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), l.v384);
            let _ = sub_635ff0(&[0_i64, l.v96, (l.v94 as i64), l.v95]);
            l.v122 = -1_i64;
            l.v105 = l.v353;
            l.v123 = (l.v353.wrapping_add(57440_i64));
            return Some(if ((l.v353.wrapping_add(66128_i64)) == -1_i64) { 327 } else { 330 });
        }
        327 => {
            return Some(328);
        }
        328 => {
            let _ = ((l.v105.wrapping_add(8266_i64)), l.v122);
            let _ = ((0_i64.wrapping_add(l.v105)), 0_i64);
            let _ = ((l.v105.wrapping_add(8269_i64)), l.v107);
            let _ = sub_636130(&[l.v123]);
            return Some(357);
        }
        329 => {
            return Some(330);
        }
        330 => {
            return Some(352);
        }
        331 => {
            l.v113 = malloc(&[736_i64]);
            return Some(if (l.v113 == 0_i64) { 332 } else { 335 });
        }
        332 => {
            return Some(333);
        }
        333 => {
            let _ = sub_16c973(&[8_i64, 736_i64]);
            return Some(691);
        }
        334 => {
            return Some(335);
        }
        335 => {
            l.v114 = l.v113;
            let _ = memcpy(&[(l.v113.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)), 176_i64]);
            let _ = (l.v114, l.v112);
            let _ = ((l.v363.wrapping_add(0_i64)), 4_i64);
            l.v347 = l.v114;
            let _ = ((l.v363.wrapping_add(1_i64)), l.v114);
            let _ = ((l.v363.wrapping_add(2_i64)), 1_i64);
            l.v118 = 1_i64;
            return Some(336);
        }
        336 => {
            return Some(if (l.v108 != (l.v46 as i64)) { 337 } else { 345 });
        }
        337 => {
            l.v119 = l.v108;
            l.v120 = l.v110;
            l.v108 = (l.v108 as i64).wrapping_add(160_i64);
            l.v110 = (l.v110 as i64).wrapping_add(1_i64) as i64;
            return Some(if ((l.v119.wrapping_add(72_i64)) == ((3.0_f64).to_bits() as i64)) { 338 } else { 344 });
        }
        338 => {
            l.v385 = l.v120;
            let _ = ((l.v388.wrapping_add(0_i64)), l.v385);
            let _ = ((l.v388.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, l.v388]);
            let _ = sub_635d40(&[(0_i64.wrapping_add(3_i64)), l.v119]);
            l.v121 = (0_i64.wrapping_add(0_i64));
            let _ = memcpy(&[l.ptr, (0_i64.wrapping_add(1_i64)), 176_i64]);
            return Some(if (l.v121 == -1_i64) { 339 } else { 341 });
        }
        339 => {
            return Some(345);
        }
        340 => {
            return Some(341);
        }
        341 => {
            return Some(if (l.v118 == (l.v363.wrapping_add(0_i64))) { 342 } else { 343 });
        }
        342 => {
            let _ = sub_18ae00(&[l.v363, l.v118, 1_i64, 8_i64, 184_i64]);
            l.v347 = (l.v363.wrapping_add(1_i64));
            return Some(343);
        }
        343 => {
            let _ = ((l.v347.wrapping_add((23_i64.wrapping_mul(l.v118)))), l.v121);
            let _ = memcpy(&[(l.v347.wrapping_add(((23_i64.wrapping_mul(0_i64)).wrapping_add(1_i64)))), l.ptr, 176_i64]);
            let _ = ((l.v363.wrapping_add(2_i64)), l.v118);
            return Some(344);
        }
        344 => {
            return Some(336);
        }
        345 => {
            l.v122 = (l.v363.wrapping_add(0_i64));
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v363.wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), l.v118);
            l.v212 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v212 as i64) != 0_i64) { 346 } else { 348 });
        }
        346 => {
            return Some(347);
        }
        347 => {
            let _ = BUG(&[]);
            return Some(348);
        }
        348 => {
            let _ = (0_i64, (0_i64.wrapping_add(1_i64)));
            l.v105 = l.v353;
            l.v123 = (l.v353.wrapping_add(57440_i64));
            return Some(if ((l.v353.wrapping_add(66128_i64)) == -1_i64) { 349 } else { 351 });
        }
        349 => {
            return Some(328);
        }
        350 => {
            return Some(351);
        }
        351 => {
            return Some(352);
        }
        352 => {
            let _ = sub_635ff0(&[(l.v105.wrapping_add(8266_i64)), l.v117, l.v115, l.v116]);
            l.v124 = (l.v105.wrapping_add(8269_i64));
            l.v212 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v212 as i64) != 0_i64) { 353 } else { 354 });
        }
        353 => {
            let _ = sub_6360a0(&[l.v124]);
            return Some(354);
        }
        354 => {
            return Some(328);
        }
        355 => {
            return Some(356);
        }
        356 => {
            return Some(357);
        }
        357 => {
            l.v125 = (l.v105.wrapping_add(3916_i64));
            l.v126 = (l.v105.wrapping_add(3917_i64));
            l.v127 = (l.v105.wrapping_add(3918_i64));
            return Some(if (l.v127 != 0_i64) { 358 } else { 367 });
        }
        358 => {
            l.v128 = (l.v126.wrapping_add(7_i64));
            return Some(359);
        }
        359 => {
            return Some(if ((l.v128.wrapping_sub(4_i64)) > 0_i64) { 360 } else { 361 });
        }
        _ => None,
    }
}

// split-helper 10/24 | addr=0x7f3ae0 | source=crates/kr-app/src/play/mod.rs:617 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7f3ae0_part9(l: &mut Locals7F3AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6360a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            let _ = free(&[(l.v128.wrapping_sub(3_i64))]);
            return Some(361);
        }
        361 => {
            return Some(if ((l.v128.wrapping_sub(1_i64)) > 0_i64) { 362 } else { 363 });
        }
        362 => {
            return Some(363);
        }
        363 => {
            return Some(if ((l.v128.wrapping_sub(7_i64)) != 0_i64) { 364 } else { 365 });
        }
        364 => {
            let _ = free(&[(l.v128.wrapping_sub(6_i64))]);
            return Some(365);
        }
        365 => {
            l.v128 = (l.v128 as i64).wrapping_add(20_i64);
            l.v127 = (l.v127 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v127 != 0_i64) { 359 } else { 366 });
        }
        366 => {
            return Some(367);
        }
        367 => {
            return Some(if (l.v125 != 0_i64) { 368 } else { 369 });
        }
        368 => {
            let _ = free(&[l.v126]);
            return Some(369);
        }
        369 => {
            let _ = ((l.v125.wrapping_add(2_i64)), l.v367);
            let _ = (l.v125, (l.v366 as i64));
            l.v212 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v212 as i64) != 0_i64) { 370 } else { 371 });
        }
        370 => {
            let _ = sub_6360a0(&[l.v107]);
            return Some(371);
        }
        371 => {
            l.v129 = malloc(&[384_i64]);
            return Some(if (l.v129 == 0_i64) { 372 } else { 374 });
        }
        372 => {
            return Some(535);
        }
        373 => {
            return Some(374);
        }
        374 => {
            l.v130 = l.v129;
            l.v131 = 5_i64;
            l.v132 = malloc(&[5_i64]);
            l.v133 = (l.s.wrapping_add(0_i64));
            return Some(if (l.v132 == 0_i64) { 375 } else { 377 });
        }
        375 => {
            return Some(532);
        }
        376 => {
            return Some(377);
        }
        377 => {
            let _ = ((l.v132.wrapping_add(4_i64)), 48_i64);
            let _ = (l.v132, 1601464680_i64);
            let _ = (l.v130, 0_i64);
            let _ = ((l.v130.wrapping_add(1_i64)), l.v132);
            let _ = ((l.v130.wrapping_add(2_i64)), 0_i64);
            l.v131 = 6_i64;
            l.v134 = malloc(&[6_i64]);
            return Some(if (l.v134 == 0_i64) { 378 } else { 380 });
        }
        378 => {
            return Some(532);
        }
        379 => {
            return Some(380);
        }
        380 => {
            let _ = ((l.v134.wrapping_add(2_i64)), 12383_i64);
            let _ = (l.v134, 1953067619_i64);
            let _ = ((l.v130.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v130.wrapping_add(4_i64)), l.v134);
            let _ = ((l.v130.wrapping_add(5_i64)), 0_i64);
            l.v131 = 10_i64;
            l.v135 = malloc(&[10_i64]);
            return Some(if (l.v135 == 0_i64) { 381 } else { 383 });
        }
        381 => {
            return Some(532);
        }
        382 => {
            return Some(383);
        }
        383 => {
            let _ = qmemcpy(&[l.v135, ("headshot_0".as_ptr() as i64), 10_i64]);
            let _ = ((l.v130.wrapping_add(6_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v130.wrapping_add(7_i64)), l.v135);
            let _ = ((l.v130.wrapping_add(8_i64)), (0_i64.wrapping_add(1_i64)));
            l.v131 = 9_i64;
            l.v136 = malloc(&[9_i64]);
            return Some(if (l.v136 == 0_i64) { 384 } else { 386 });
        }
        384 => {
            return Some(532);
        }
        385 => {
            return Some(386);
        }
        386 => {
            let _ = (l.v136, 6874583634170044788_i64);
            let _ = ((l.v136.wrapping_add(8_i64)), 48_i64);
            let _ = ((l.v130.wrapping_add(9_i64)), 0_i64);
            let _ = ((l.v130.wrapping_add(10_i64)), l.v136);
            let _ = ((l.v130.wrapping_add(11_i64)), 0_i64);
            l.v131 = 9_i64;
            l.v137 = malloc(&[9_i64]);
            return Some(if (l.v137 == 0_i64) { 387 } else { 389 });
        }
        387 => {
            return Some(532);
        }
        388 => {
            return Some(389);
        }
        389 => {
            let _ = (l.v137, 6874583634170044788_i64);
            let _ = ((l.v137.wrapping_add(8_i64)), 49_i64);
            let _ = ((l.v130.wrapping_add(12_i64)), 0_i64);
            let _ = ((l.v130.wrapping_add(13_i64)), l.v137);
            let _ = ((l.v130.wrapping_add(14_i64)), 0_i64);
            l.v131 = 6_i64;
            l.v138 = malloc(&[6_i64]);
            return Some(if (l.v138 == 0_i64) { 390 } else { 392 });
        }
        390 => {
            return Some(532);
        }
        391 => {
            return Some(392);
        }
        392 => {
            let _ = ((l.v138.wrapping_add(2_i64)), 12383_i64);
            let _ = (l.v138, 1886221674_i64);
            let _ = ((l.v130.wrapping_add(15_i64)), 0_i64);
            let _ = ((l.v130.wrapping_add(16_i64)), l.v138);
            let _ = ((l.v130.wrapping_add(17_i64)), 0_i64);
            l.v131 = 6_i64;
            l.v139 = malloc(&[6_i64]);
            return Some(if (l.v139 == 0_i64) { 393 } else { 395 });
        }
        393 => {
            return Some(532);
        }
        394 => {
            return Some(395);
        }
        395 => {
            let _ = ((l.v139.wrapping_add(2_i64)), 12639_i64);
            let _ = (l.v139, 1886221674_i64);
            let _ = ((l.v130.wrapping_add(18_i64)), 0_i64);
            let _ = ((l.v130.wrapping_add(19_i64)), l.v139);
            let _ = ((l.v130.wrapping_add(20_i64)), 0_i64);
            l.v131 = 6_i64;
            l.v140 = malloc(&[6_i64]);
            return Some(if (l.v140 == 0_i64) { 396 } else { 398 });
        }
        396 => {
            return Some(532);
        }
        397 => {
            return Some(398);
        }
        398 => {
            let _ = ((l.v140.wrapping_add(2_i64)), 12383_i64);
            let _ = (l.v140, 1885697139_i64);
            let _ = ((l.v130.wrapping_add(21_i64)), 0_i64);
            let _ = ((l.v130.wrapping_add(22_i64)), l.v140);
            let _ = ((l.v130.wrapping_add(23_i64)), 0_i64);
            l.v131 = 6_i64;
            l.v141 = malloc(&[6_i64]);
            return Some(if (l.v141 == 0_i64) { 399 } else { 401 });
        }
        399 => {
            return Some(532);
        }
        _ => None,
    }
}

// split-helper 11/24 | addr=0x7f3ae0 | source=crates/kr-app/src/play/mod.rs:617 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7f3ae0_part10(l: &mut Locals7F3AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9c94d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            return Some(401);
        }
        401 => {
            let _ = ((l.v141.wrapping_add(2_i64)), 12639_i64);
            let _ = (l.v141, 1885697139_i64);
            let _ = ((l.v130.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.v130.wrapping_add(25_i64)), l.v141);
            let _ = ((l.v130.wrapping_add(26_i64)), 0_i64);
            l.v131 = 7_i64;
            l.v142 = malloc(&[7_i64]);
            return Some(if (l.v142 == 0_i64) { 402 } else { 404 });
        }
        402 => {
            return Some(532);
        }
        403 => {
            return Some(404);
        }
        404 => {
            let _ = ((l.v142.wrapping_add(3_i64)), 811558244_i64);
            let _ = (l.v142, 1684630643_i64);
            let _ = ((l.v130.wrapping_add(27_i64)), 0_i64);
            let _ = ((l.v130.wrapping_add(28_i64)), l.v142);
            let _ = ((l.v130.wrapping_add(29_i64)), 0_i64);
            l.v131 = 8_i64;
            l.v143 = malloc(&[8_i64]);
            return Some(if (l.v143 == 0_i64) { 405 } else { 407 });
        }
        405 => {
            return Some(532);
        }
        406 => {
            return Some(407);
        }
        407 => {
            let _ = (l.v143, 3485622711322698599_i64);
            let _ = ((l.v130.wrapping_add(30_i64)), 0_i64);
            let _ = ((l.v130.wrapping_add(31_i64)), l.v143);
            let _ = ((l.v130.wrapping_add(32_i64)), 0_i64);
            l.v131 = 11_i64;
            l.v144 = malloc(&[11_i64]);
            return Some(if (l.v144 == 0_i64) { 408 } else { 410 });
        }
        408 => {
            return Some(532);
        }
        409 => {
            return Some(410);
        }
        410 => {
            let _ = qmemcpy(&[l.v144, ("melee_equip".as_ptr() as i64), 11_i64]);
            let _ = ((l.v130.wrapping_add(33_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v130.wrapping_add(34_i64)), l.v144);
            let _ = ((l.v130.wrapping_add(35_i64)), (0_i64.wrapping_add(2_i64)));
            l.v131 = 9_i64;
            l.v145 = malloc(&[9_i64]);
            return Some(if (l.v145 == 0_i64) { 411 } else { 413 });
        }
        411 => {
            return Some(532);
        }
        412 => {
            return Some(413);
        }
        413 => {
            let _ = (l.v145, 8028074733162494053_i64);
            let _ = ((l.v145.wrapping_add(8_i64)), 110_i64);
            let _ = ((l.v130.wrapping_add(36_i64)), 0_i64);
            let _ = ((l.v130.wrapping_add(37_i64)), l.v145);
            let _ = ((l.v130.wrapping_add(38_i64)), 0_i64);
            l.v131 = 6_i64;
            l.v146 = malloc(&[6_i64]);
            return Some(if (l.v146 == 0_i64) { 414 } else { 416 });
        }
        414 => {
            return Some(532);
        }
        415 => {
            return Some(416);
        }
        416 => {
            let _ = ((l.v146.wrapping_add(2_i64)), 12639_i64);
            let _ = (l.v146, 1868786034_i64);
            let _ = ((l.v130.wrapping_add(39_i64)), 0_i64);
            let _ = ((l.v130.wrapping_add(40_i64)), l.v146);
            let _ = ((l.v130.wrapping_add(41_i64)), 0_i64);
            l.v131 = 6_i64;
            l.v147 = malloc(&[6_i64]);
            return Some(if (l.v147 == 0_i64) { 417 } else { 419 });
        }
        417 => {
            return Some(532);
        }
        418 => {
            return Some(419);
        }
        419 => {
            let _ = ((l.v147.wrapping_add(2_i64)), 12895_i64);
            let _ = (l.v147, 1868786034_i64);
            let _ = ((l.v130.wrapping_add(42_i64)), 0_i64);
            let _ = ((l.v130.wrapping_add(43_i64)), l.v147);
            let _ = ((l.v130.wrapping_add(44_i64)), 0_i64);
            l.v131 = 6_i64;
            l.v148 = malloc(&[6_i64]);
            return Some(if (l.v148 == 0_i64) { 420 } else { 422 });
        }
        420 => {
            return Some(532);
        }
        421 => {
            return Some(422);
        }
        422 => {
            let _ = ((l.v148.wrapping_add(2_i64)), 12383_i64);
            let _ = (l.v148, 1801677168_i64);
            let _ = ((l.v130.wrapping_add(45_i64)), 0_i64);
            let _ = ((l.v130.wrapping_add(46_i64)), l.v148);
            let _ = ((l.v130.wrapping_add(47_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 16_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v130);
            let _ = ((0_i64.wrapping_add(2_i64)), 16_i64);
            l.v149 = (l.v353.wrapping_add(42528_i64));
            l.v150 = (l.v149.wrapping_add(32_i64));
            return Some(if (l.v150 == 0_i64) { 423 } else { 437 });
        }
        423 => {
            return Some(if (l.v133 == -1_i64) { 424 } else { 431 });
        }
        424 => {
            l.v177 = 16_i64;
            return Some(425);
        }
        425 => {
            l.v195 = (l.v130.wrapping_add(1_i64));
            return Some(426);
        }
        426 => {
            return Some(if ((l.v195.wrapping_sub(1_i64)) != 0_i64) { 427 } else { 428 });
        }
        427 => {
            return Some(428);
        }
        428 => {
            l.v195 = (l.v195 as i64).wrapping_add(3_i64);
            l.v177 = (l.v177 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v177 != 0_i64) { 426 } else { 429 });
        }
        429 => {
            return Some(514);
        }
        430 => {
            return Some(431);
        }
        431 => {
            l.v172 = (l.v130.wrapping_add(48_i64));
            l.v356 = 16_i64;
            return Some(432);
        }
        432 => {
            l.v173 = l.v130;
            return Some(433);
        }
        433 => {
            l.v174 = (l.v130.wrapping_add(3_i64));
            l.v175 = (l.v130.wrapping_add(1_i64));
            l.v176 = (l.v130.wrapping_add(2_i64));
            let _ = sub_9c94d0(&[l.v133, l.v175, l.v176, 1_i64, 0_i64, 0_i64]);
            let _ = sub_9c94d0(&[l.v133, l.v175, l.v176, 0_i64, 2_i64, 0_i64]);
            l.v130 = l.v174;
            return Some(if (l.v174 != l.v172) { 433 } else { 434 });
        }
        434 => {
            l.v130 = l.v173;
            return Some(435);
        }
        435 => {
            l.v177 = l.v356;
            return Some(510);
        }
        436 => {
            return Some(437);
        }
        437 => {
            l.v151 = ((l.v149.wrapping_add(24_i64)) as f64);
            l.v152 = ((l.v151 as i64).wrapping_add((736_i64.wrapping_mul(l.v150))));
            l.v45 = ((l.v353.wrapping_add(42520_i64)) as u64);
            l.v356 = 16_i64;
            l.v44 = 9223372036854775807_i64;
            l.v373 = l.v152;
            l.v372 = ((l.v45 as i64) as u64);
            return Some(438);
        }
        438 => {
            l.v153 = ((l.v151 as i64).wrapping_add(72_i64));
            return Some(if (l.v153 == 0_i64) { 439 } else { 441 });
        }
        439 => {
            return Some(502);
        }
        _ => None,
    }
}

// split-helper 12/24 | addr=0x7f3ae0 | source=crates/kr-app/src/play/mod.rs:617 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7f3ae0_part11(l: &mut Locals7F3AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            return Some(441);
        }
        441 => {
            l.v154 = ((l.v151 as i64).wrapping_add(64_i64));
            l.v155 = (l.v154.wrapping_add(l.v153));
            return Some(442);
        }
        442 => {
            return Some(443);
        }
        443 => {
            return Some(if true { 444 } else { 453 });
        }
        444 => {
            l.v156 = (9223372036854775807_i64 as u64);
            return Some(if (l.v154 <= ((9.223372036854775e18_f64).to_bits() as i64)) { 445 } else { 446 });
        }
        445 => {
            l.v156 = (l.v154 as u64);
            return Some(446);
        }
        446 => {
            l.v154 = (l.v154 as i64).wrapping_add(1_i64) as i64;
            return Some(if ((l.v156 as i64) < ((l.v45 as i64).wrapping_add(32_i64))) { 447 } else { 449 });
        }
        447 => {
            return Some(453);
        }
        448 => {
            return Some(449);
        }
        449 => {
            return Some(if (l.v154 == l.v155) { 450 } else { 452 });
        }
        450 => {
            return Some(502);
        }
        451 => {
            return Some(452);
        }
        452 => {
            return Some(443);
        }
        453 => {
            l.v368 = l.v155;
            let _ = (((l.v383 as i64).wrapping_add(0_i64)), (l.v151 as i64));
            l.v52 = ((((l.v45 as i64).wrapping_add(24_i64)).wrapping_add((2696_i64.wrapping_mul((l.v156 as i64))))) as u64);
            l.v348 = ((l.v52 as i64) as u64);
            l.v157 = ((l.v52 as i64).wrapping_add(2000_i64));
            l.v158 = ((l.v52 as i64).wrapping_add(2008_i64));
            l.v159 = 8_i64;
            return Some(454);
        }
        454 => {
            return Some(if (((0_i64.wrapping_add(l.v159)) != l.v158) || (bcmp(&[(0_i64.wrapping_add((l.v159.wrapping_sub(8_i64)))), l.v157, l.v158]) != 0_i64)) { 455 } else { 463 });
        }
        455 => {
            l.v159 = (l.v159 as i64).wrapping_add(16_i64);
            return Some(if (l.v159 == 6472_i64) { 456 } else { 462 });
        }
        456 => {
            l.v157 = 0_i64;
            l.v160 = ((l.v348 as i64) as u64);
            l.v133 = (l.s.wrapping_add(0_i64));
            return Some(if (((l.v348 as i64).wrapping_add(2336_i64)) == -1_i64) { 457 } else { 459 });
        }
        457 => {
            return Some(467);
        }
        458 => {
            return Some(459);
        }
        459 => {
            return Some(460);
        }
        460 => {
            l.v161 = ((l.v160 as i64).wrapping_add(2344_i64));
            l.v160 = (((l.v160 as i64).wrapping_add(2352_i64)) as u64);
            return Some(468);
        }
        461 => {
            return Some(462);
        }
        462 => {
            return Some(454);
        }
        463 => {
            l.v160 = ((l.v348 as i64) as u64);
            l.v133 = (l.s.wrapping_add(0_i64));
            return Some(if (((l.v348 as i64).wrapping_add(2336_i64)) != -1_i64) { 464 } else { 466 });
        }
        464 => {
            return Some(460);
        }
        465 => {
            return Some(466);
        }
        466 => {
            return Some(467);
        }
        467 => {
            l.v161 = 0_i64;
            return Some(468);
        }
        468 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 1_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 2_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), l.v157);
            let _ = ((l.v390 as i64), l.v158);
            l.v370 = l.v161;
            let _ = (((l.v390 as i64).wrapping_add(1_i64)), l.v161);
            l.v391 = ((l.v160 as i64) as i128);
            let _ = ((l.v393 as i64), 0_i64);
            l.v162 = 0_i64;
            return Some(469);
        }
        469 => {
            l.v164 = (l.v162.wrapping_add(1_i64));
            l.v165 = (2_i64.wrapping_mul(l.v162));
            l.v166 = (0_i64.wrapping_add((l.v165.wrapping_add(3_i64))));
            return Some(if (l.v166 != 0_i64) { 470 } else { 472 });
        }
        470 => {
            l.v167 = (0_i64.wrapping_add((l.v165.wrapping_add(3_i64))));
            return Some(479);
        }
        471 => {
            return Some(472);
        }
        472 => {
            l.v166 = l.v370;
            return Some(if (l.v370 == 0_i64) { 473 } else { 475 });
        }
        473 => {
            return Some(500);
        }
        474 => {
            return Some(475);
        }
        475 => {
            l.v167 = ((l.v390 as i64).wrapping_add(1_i64));
            l.v212 = ((if (l.v164 == 2_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v164 = 2_i64;
            return Some(if ((l.v212 as i64) != 0_i64) { 476 } else { 478 });
        }
        476 => {
            return Some(500);
        }
        477 => {
            return Some(478);
        }
        478 => {
            return Some(479);
        }
        479 => {
            l.v349 = l.v164;
            l.v131 = (l.v167.wrapping_add(1_i64));
            return Some(if (l.v131 != 0_i64) { 480 } else { 499 });
        }
        _ => None,
    }
}

// split-helper 13/24 | addr=0x7f3ae0 | source=crates/kr-app/src/play/mod.rs:617 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7f3ae0_part12(l: &mut Locals7F3AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d2b860 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            l.v168 = l.v130;
            return Some(if (l.v356 != 0_i64) { 481 } else { 488 });
        }
        481 => {
            l.v169 = 0_i64;
            return Some(482);
        }
        482 => {
            return Some(if (((l.v168.wrapping_add((l.v169.wrapping_add(2_i64)))) != l.v131) || (bcmp(&[(l.v168.wrapping_add((l.v169.wrapping_add(1_i64)))), l.v166, l.v131]) != 0_i64)) { 483 } else { 487 });
        }
        483 => {
            l.v169 = (l.v169 as i64).wrapping_add(3_i64);
            return Some(if ((3_i64.wrapping_mul(l.v356)) == l.v169) { 484 } else { 486 });
        }
        484 => {
            return Some(489);
        }
        485 => {
            return Some(486);
        }
        486 => {
            return Some(482);
        }
        487 => {
            l.v133 = (l.s.wrapping_add(0_i64));
            l.v130 = l.v168;
            return Some(498);
        }
        488 => {
            return Some(489);
        }
        489 => {
            return Some(if (l.v131 < 0_i64) { 490 } else { 492 });
        }
        490 => {
            return Some(812);
        }
        491 => {
            return Some(492);
        }
        492 => {
            l.v170 = malloc(&[l.v131]);
            return Some(if (l.v170 == 0_i64) { 493 } else { 495 });
        }
        493 => {
            return Some(532);
        }
        494 => {
            return Some(495);
        }
        495 => {
            l.v374 = l.v170;
            let _ = memcpy(&[l.v170, l.v166, l.v131]);
            l.v171 = l.v356;
            l.v133 = (l.s.wrapping_add(0_i64));
            l.v130 = l.v168;
            return Some(if (l.v356 == (0_i64.wrapping_add(0_i64))) { 496 } else { 497 });
        }
        496 => {
            let _ = sub_224400(&[0_i64]);
            l.v130 = (0_i64.wrapping_add(1_i64));
            return Some(497);
        }
        497 => {
            l.v163 = (3_i64.wrapping_mul(l.v356));
            let _ = ((l.v130.wrapping_add(l.v163)), l.v131);
            let _ = ((l.v130.wrapping_add((l.v163.wrapping_add(1_i64)))), l.v374);
            let _ = ((l.v130.wrapping_add((l.v163.wrapping_add(2_i64)))), l.v131);
            l.v356 = (l.v356 as i64).wrapping_add(1_i64) as i64;
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v171.wrapping_add(1_i64)));
            return Some(498);
        }
        498 => {
            return Some(499);
        }
        499 => {
            l.v162 = 1_i64;
            return Some(if (l.v349 != 2_i64) { 469 } else { 500 });
        }
        500 => {
            l.v155 = l.v368;
            l.v151 = (((l.v383 as i64).wrapping_add(0_i64)) as f64);
            l.v152 = l.v373;
            l.v45 = ((l.v372 as i64) as u64);
            l.v44 = 9223372036854775807_i64;
            return Some(if (l.v154 != l.v368) { 442 } else { 501 });
        }
        501 => {
            return Some(502);
        }
        502 => {
            let _ = ((l.v151 as i64), 736_i64);
            return Some(if ((l.v151 as i64) != l.v152) { 438 } else { 503 });
        }
        503 => {
            l.v130 = (0_i64.wrapping_add(1_i64));
            return Some(if (l.v133 == -1_i64) { 504 } else { 506 });
        }
        504 => {
            return Some(435);
        }
        505 => {
            return Some(506);
        }
        506 => {
            l.v177 = l.v356;
            return Some(if (l.v356 != 0_i64) { 507 } else { 509 });
        }
        507 => {
            l.v172 = ((0_i64.wrapping_add(1_i64)).wrapping_add((24_i64.wrapping_mul(l.v356))));
            return Some(432);
        }
        508 => {
            return Some(509);
        }
        509 => {
            return Some(510);
        }
        510 => {
            return Some(if (l.v177 != 0_i64) { 511 } else { 513 });
        }
        511 => {
            return Some(425);
        }
        512 => {
            return Some(513);
        }
        513 => {
            return Some(514);
        }
        514 => {
            l.v5 = l.v353;
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 515 } else { 516 });
        }
        515 => {
            let _ = free(&[l.v130]);
            return Some(516);
        }
        516 => {
            l.v178 = sub_d2b860(&[(l.v353.wrapping_add(12080_i64))]);
            return Some(if ((l.v178.wrapping_add(16_i64)) != 0_i64) { 517 } else { 518 });
        }
        517 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(518);
        }
        518 => {
            let _ = ((l.v178.wrapping_add(56_i64)), 0_i64);
            l.v179 = (l.v353.wrapping_add(42544_i64));
            l.v180 = ((l.v179.wrapping_add(1816_i64)) as i8);
            return Some(if ((l.v180 as i64) != (l.v353.wrapping_add(24960_i64))) { 519 } else { 520 });
        }
        519 => {
            let _ = ((l.v353.wrapping_add(24960_i64)), (l.v180 as i64));
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v353.wrapping_add(24952_i64))]); 0_i64 });
            return Some(520);
        }
        _ => None,
    }
}

// split-helper 14/24 | addr=0x7f3ae0 | source=crates/kr-app/src/play/mod.rs:617 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7f3ae0_part13(l: &mut Locals7F3AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        520 => {
            l.v181 = ((l.v353.wrapping_add(43624_i64)) as f64);
            return Some(if ((l.v353.wrapping_add(24880_i64)) != (l.v181 as i64)) { 521 } else { 522 });
        }
        521 => {
            let _ = ((l.v353.wrapping_add(24880_i64)), (l.v181 as i64));
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v353.wrapping_add(24952_i64))]); 0_i64 });
            return Some(522);
        }
        522 => {
            l.v182 = (((l.v353.wrapping_add(42368_i64)).wrapping_mul((((60.0_f64).to_bits() as i64).wrapping_mul(((1000.0_f64).to_bits() as i64))))) as f64);
            return Some(if ((l.v353.wrapping_add(24920_i64)) != (l.v182 as i64)) { 523 } else { 524 });
        }
        523 => {
            let _ = ((l.v353.wrapping_add(24920_i64)), (l.v182 as i64));
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v353.wrapping_add(24952_i64))]); 0_i64 });
            return Some(524);
        }
        524 => {
            l.v131 = (l.size as i64);
            return Some(if ((l.size as i64) != 0_i64) { 525 } else { 537 });
        }
        525 => {
            l.v183 = l.v409;
            l.v184 = malloc(&[(l.size as i64)]);
            return Some(if (l.v184 != 0_i64) { 526 } else { 531 });
        }
        526 => {
            l.v185 = l.v184;
            let _ = memcpy(&[l.v184, l.v183, l.v131]);
            return Some(if ((l.v353.wrapping_add(25696_i64)) != 0_i64) { 527 } else { 529 });
        }
        527 => {
            return Some(539);
        }
        528 => {
            return Some(529);
        }
        529 => {
            return Some(541);
        }
        530 => {
            return Some(531);
        }
        531 => {
            return Some(532);
        }
        532 => {
            let _ = sub_16c973(&[1_i64, l.v131]);
            return Some(533);
        }
        533 => {
            let _ = sub_16c973(&[1_i64, 22_i64]);
            return Some(534);
        }
        534 => {
            let _ = sub_16c973(&[1_i64, 3_i64]);
            return Some(535);
        }
        535 => {
            let _ = sub_16c973(&[8_i64, 384_i64]);
            return Some(536);
        }
        536 => {
            let _ = sub_172658(&[(l.v37 as i64), (l.v38 as i64), 0_i64]);
            return Some(537);
        }
        537 => {
            l.v185 = 1_i64;
            return Some(if ((l.v353.wrapping_add(25696_i64)) != 0_i64) { 538 } else { 540 });
        }
        538 => {
            return Some(539);
        }
        539 => {
            let _ = free(&[(l.v353.wrapping_add(25704_i64))]);
            return Some(540);
        }
        540 => {
            return Some(541);
        }
        541 => {
            let _ = ((l.v353.wrapping_add(25696_i64)), l.v131);
            let _ = ((l.v353.wrapping_add(25704_i64)), l.v185);
            let _ = ((l.v353.wrapping_add(25712_i64)), l.v131);
            l.v131 = (l.v179.wrapping_add(1032_i64));
            return Some(if (l.v131 != 0_i64) { 542 } else { 549 });
        }
        542 => {
            l.v186 = (l.v179.wrapping_add(1024_i64));
            l.v187 = malloc(&[(l.v179.wrapping_add(1032_i64))]);
            return Some(if (l.v187 == 0_i64) { 543 } else { 545 });
        }
        543 => {
            return Some(532);
        }
        544 => {
            return Some(545);
        }
        545 => {
            l.v188 = l.v187;
            let _ = memcpy(&[l.v187, l.v186, l.v131]);
            return Some(if ((l.v353.wrapping_add(25720_i64)) != 0_i64) { 546 } else { 548 });
        }
        546 => {
            return Some(547);
        }
        547 => {
            let _ = free(&[(l.v353.wrapping_add(25728_i64))]);
            return Some(548);
        }
        548 => {
            return Some(553);
        }
        549 => {
            l.v188 = 1_i64;
            return Some(if ((l.v353.wrapping_add(25720_i64)) != 0_i64) { 550 } else { 552 });
        }
        550 => {
            return Some(547);
        }
        551 => {
            return Some(552);
        }
        552 => {
            return Some(553);
        }
        553 => {
            let _ = ((l.v353.wrapping_add(25720_i64)), l.v131);
            let _ = ((l.v353.wrapping_add(25728_i64)), l.v188);
            let _ = ((l.v353.wrapping_add(25736_i64)), l.v131);
            l.v131 = (l.v179.wrapping_add(1032_i64));
            return Some(if (l.v131 != 0_i64) { 554 } else { 561 });
        }
        554 => {
            l.v189 = (l.v179.wrapping_add(1024_i64));
            l.v190 = malloc(&[(l.v179.wrapping_add(1032_i64))]);
            return Some(if (l.v190 == 0_i64) { 555 } else { 557 });
        }
        555 => {
            return Some(532);
        }
        556 => {
            return Some(557);
        }
        557 => {
            l.v191 = l.v190;
            let _ = memcpy(&[l.v190, l.v189, l.v131]);
            return Some(if ((l.v353.wrapping_add(25744_i64)) != 0_i64) { 558 } else { 560 });
        }
        558 => {
            return Some(559);
        }
        559 => {
            let _ = free(&[(l.v353.wrapping_add(25752_i64))]);
            return Some(560);
        }
        _ => None,
    }
}

// split-helper 15/24 | addr=0x7f3ae0 | source=crates/kr-app/src/play/mod.rs:617 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7f3ae0_part14(l: &mut Locals7F3AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_21d450 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30c7e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a59070 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            return Some(565);
        }
        561 => {
            l.v191 = 1_i64;
            return Some(if ((l.v353.wrapping_add(25744_i64)) != 0_i64) { 562 } else { 564 });
        }
        562 => {
            return Some(559);
        }
        563 => {
            return Some(564);
        }
        564 => {
            return Some(565);
        }
        565 => {
            let _ = ((l.v353.wrapping_add(25744_i64)), l.v131);
            let _ = ((l.v353.wrapping_add(25752_i64)), l.v191);
            let _ = ((l.v353.wrapping_add(25760_i64)), l.v131);
            return Some(if ((l.v179.wrapping_add(1056_i64)) != 0_i64) { 566 } else { 569 });
        }
        566 => {
            let _ = sub_30c7e0(&[0_i64, (l.v179.wrapping_add(1048_i64))]);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v408 as i64));
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = sub_30d440(&[(l.v366 as i64), 0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 567 } else { 568 });
        }
        567 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(568);
        }
        568 => {
            return Some(576);
        }
        569 => {
            l.v131 = (l.size as i64);
            return Some(if ((l.size as i64) != 0_i64) { 570 } else { 574 });
        }
        570 => {
            l.v192 = l.v409;
            l.v193 = malloc(&[(l.size as i64)]);
            return Some(if (l.v193 == 0_i64) { 571 } else { 573 });
        }
        571 => {
            return Some(532);
        }
        572 => {
            return Some(573);
        }
        573 => {
            l.v194 = l.v193;
            let _ = memcpy(&[l.v193, l.v192, l.v131]);
            return Some(575);
        }
        574 => {
            l.v194 = 1_i64;
            return Some(575);
        }
        575 => {
            let _ = ((l.v366 as i64), l.v131);
            let _ = (((l.v366 as i64).wrapping_add(1_i64)), l.v194);
            l.v367 = l.v131;
            return Some(576);
        }
        576 => {
            return Some(if ((l.v353.wrapping_add(25840_i64)) != 0_i64) { 577 } else { 578 });
        }
        577 => {
            let _ = free(&[(l.v353.wrapping_add(25848_i64))]);
            return Some(578);
        }
        578 => {
            let _ = ((l.v353.wrapping_add(25856_i64)), l.v367);
            let _ = ((l.v353.wrapping_add(25840_i64)), (l.v366 as i64));
            l.v199 = 1_i64;
            return Some(if (((l.v179.wrapping_add(1088_i64)) == -1_i64) || ((l.v179.wrapping_add(1104_i64)) == 0_i64)) { 579 } else { 580 });
        }
        579 => {
            l.v200 = (l.v353.wrapping_add(12080_i64));
            return Some(584);
        }
        580 => {
            l.v200 = (l.v353.wrapping_add(12080_i64));
            return Some(if ((l.v179.wrapping_add(1112_i64)) != -1_i64) { 581 } else { 583 });
        }
        581 => {
            let _ = sub_a59070(&[0_i64, (l.v179.wrapping_add(1120_i64)), (l.v179.wrapping_add(1128_i64)), 8_i64, 0_i64]);
            l.v199 = (0_i64.wrapping_add(1_i64));
            l.v201 = (0_i64.wrapping_add(0_i64));
            l.v202 = (0_i64.wrapping_add(2_i64));
            return Some(585);
        }
        582 => {
            return Some(583);
        }
        583 => {
            return Some(584);
        }
        584 => {
            l.v201 = 0_i64;
            l.v202 = 0_i64;
            return Some(585);
        }
        585 => {
            return Some(if ((l.v353.wrapping_add(25864_i64)) != 0_i64) { 586 } else { 587 });
        }
        586 => {
            let _ = free(&[(l.v353.wrapping_add(25872_i64))]);
            return Some(587);
        }
        587 => {
            let _ = ((l.v353.wrapping_add(25864_i64)), l.v201);
            let _ = ((l.v353.wrapping_add(25872_i64)), l.v199);
            let _ = ((l.v353.wrapping_add(25880_i64)), l.v202);
            let _ = ((l.v353.wrapping_add(57409_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(52534_i64)), 0_i64);
            let _ = memset(&[(l.v353.wrapping_add(51144_i64)), 0_i64, 560_i64]);
            let _ = ((l.v353.wrapping_add(52512_i64)), 1_i64);
            let _ = ((l.v353.wrapping_add(51712_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(51728_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(51744_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(51760_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(51775_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(51784_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(51800_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(51816_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(51832_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(51847_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(52016_i64)), 4607182418800017408_i64);
            let _ = ((l.v353.wrapping_add(52504_i64)), 0_i64);
            return Some(if ((l.v353.wrapping_add(50936_i64)) != 0_i64) { 588 } else { 589 });
        }
        588 => {
            let _ = ((l.v353.wrapping_add(50936_i64)), 0_i64);
            return Some(589);
        }
        589 => {
            let _ = ((l.v353.wrapping_add(50928_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(51984_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(52508_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(49136_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(52024_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(52536_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(51952_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(51120_i64)), 2_i64);
            let _ = ((l.v353.wrapping_add(49152_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(52533_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(50968_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(52530_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(51904_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(51056_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(51040_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(51088_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(51104_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(51000_i64)), 0_i64);
            l.v203 = (l.v353.wrapping_add(50960_i64));
            return Some(if (l.v203 == (l.v353.wrapping_add(50944_i64))) { 590 } else { 591 });
        }
        590 => {
            let _ = sub_21d450(&[(l.v353.wrapping_add(50944_i64))]);
            return Some(591);
        }
        591 => {
            let _ = (((l.v353.wrapping_add(50952_i64)).wrapping_add((32_i64.wrapping_mul(l.v203)))), 16_i64);
            let _ = ((l.v353.wrapping_add(50960_i64)), (l.v203.wrapping_add(1_i64)));
            return Some(if (l.v411 == -1_i64) { 592 } else { 597 });
        }
        592 => {
            let _ = ((l.v353.wrapping_add(57426_i64)), 0_i64);
            return Some(if ((l.v353.wrapping_add(57431_i64)) != 0_i64) { 593 } else { 595 });
        }
        593 => {
            return Some(650);
        }
        594 => {
            return Some(595);
        }
        595 => {
            let _ = ((l.v353.wrapping_add(51008_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(51024_i64)), 0_i64);
            l.v207 = 0_i64;
            return Some(647);
        }
        596 => {
            return Some(597);
        }
        597 => {
            l.v204 = l.v412;
            l.v205 = ((l.v413 as i64) as u64);
            return Some(if ((l.v413 as i64) >= 4_i64) { 598 } else { 618 });
        }
        598 => {
            return Some(match (l.v412.wrapping_add(96_i64)) {
                0_i64 => 600, /* unrecovered variant at 0x7f3ae0 */
                1_i64 => 602, /* unrecovered variant at 0x7f3ae0 */
                2_i64 => 604, /* unrecovered variant at 0x7f3ae0 */
                3_i64 => 612, /* unrecovered variant at 0x7f3ae0 */
                _ => 615, /* unrecovered default arm at 0x7f3ae0 */
            });
        }
        599 => {
            return Some(600);
        }
        _ => None,
    }
}

// split-helper 16/24 | addr=0x7f3ae0 | source=crates/kr-app/src/play/mod.rs:617 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7f3ae0_part15(l: &mut Locals7F3AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a32770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        600 => {
            return Some(619);
        }
        601 => {
            return Some(602);
        }
        602 => {
            l.v206 = ((l.v412.wrapping_add(97_i64)) as i8);
            return Some(617);
        }
        603 => {
            return Some(604);
        }
        604 => {
            l.v210 = (l.v412.wrapping_add(104_i64));
            return Some(if (l.v210 != 0_i64) { 605 } else { 609 });
        }
        605 => {
            return Some(if (l.v210 == 1_i64) { 606 } else { 607 });
        }
        606 => {
            l.v211 = ((l.v412.wrapping_add(112_i64)) as f64);
            return Some(608);
        }
        607 => {
            l.v211 = ((l.v412.wrapping_add(112_i64)) as f64);
            return Some(608);
        }
        608 => {
            return Some(610);
        }
        609 => {
            l.v214 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v412.wrapping_add(112_i64)), 0_i64]), 0_i64]) as i128);
            l.v211 = (((_mm_unpackhi_pd(&[(l.v214 as i64), (l.v214 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v214 as i64).wrapping_add(0_i64)))) as f64);
            return Some(610);
        }
        610 => {
            l.v212 = ((if ((l.v211 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(613);
        }
        611 => {
            return Some(612);
        }
        612 => {
            l.v212 = ((if ((l.v412.wrapping_add(120_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(613);
        }
        613 => {
            l.v206 = ((if (l.v212 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) as i8);
            return Some(617);
        }
        614 => {
            return Some(615);
        }
        615 => {
            l.v206 = (1_i64 as i8);
            return Some(617);
        }
        616 => {
            return Some(617);
        }
        617 => {
            return Some(620);
        }
        618 => {
            return Some(619);
        }
        619 => {
            l.v206 = (0_i64 as i8);
            return Some(620);
        }
        620 => {
            let _ = ((l.v353.wrapping_add(57426_i64)), (l.v206 as i64));
            return Some(if ((l.v353.wrapping_add(57431_i64)) == 0_i64) { 621 } else { 649 });
        }
        621 => {
            l.v207 = 0_i64;
            l.v215 = 0_i64;
            let _ = (((l.v216 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            return Some(if ((l.v205 as i64) == 0_i64) { 622 } else { 624 });
        }
        622 => {
            return Some(629);
        }
        623 => {
            return Some(624);
        }
        624 => {
            let _ = (((l.v217 as i64).wrapping_add(0_i64)), sub_a32770(&[l.v204]));
            l.v216 = (_mm_and_pd(&[_mm_cmpord_sd(&[(l.v217 as i64), (l.v217 as i64)]), (l.v217 as i64)]) as i128);
            return Some(if ((l.v205 as i64) == 1_i64) { 625 } else { 627 });
        }
        625 => {
            l.v215 = 0_i64;
            l.v207 = 0_i64;
            return Some(629);
        }
        626 => {
            return Some(627);
        }
        627 => {
            let _ = (l.s, (l.v216 as i64));
            let _ = (((l.v218 as i64).wrapping_add(0_i64)), sub_a32770(&[(l.v204.wrapping_add(32_i64))]));
            l.v215 = ((_mm_cmpord_sd(&[(l.v218 as i64), (l.v218 as i64)]).wrapping_add(0_i64)) & ((l.v218 as i64).wrapping_add(0_i64)));
            return Some(if ((l.v205 as i64) <= 2_i64) { 628 } else { 630 });
        }
        628 => {
            l.v207 = 0_i64;
            let _ = (((l.v216 as i64).wrapping_add(0_i64)), (l.s.wrapping_add(0_i64)));
            return Some(629);
        }
        629 => {
            let _ = ((l.v353.wrapping_add(51008_i64)), ((l.v216 as i64).wrapping_add(0_i64)));
            let _ = ((l.v353.wrapping_add(51016_i64)), l.v215);
            let _ = ((l.v353.wrapping_add(51024_i64)), 0_i64);
            return Some(646);
        }
        630 => {
            l.v357 = l.v215;
            let _ = (((l.v219 as i64).wrapping_add(0_i64)), sub_a32770(&[(l.v204.wrapping_add(64_i64))]));
            let _ = ((l.v353.wrapping_add(51008_i64)), (l.s.wrapping_add(0_i64)));
            let _ = ((l.v353.wrapping_add(51016_i64)), l.v357);
            let _ = ((l.v353.wrapping_add(51024_i64)), ((_mm_cmpord_sd(&[(l.v219 as i64), (l.v219 as i64)]).wrapping_add(0_i64)) & ((l.v219 as i64).wrapping_add(0_i64))));
            return Some(if ((l.v205 as i64) >= 6_i64) { 631 } else { 633 });
        }
        631 => {
            let _ = (((l.v220 as i64).wrapping_add(0_i64)), sub_a32770(&[(l.v204.wrapping_add(160_i64))]));
            let _ = (l.s, _mm_and_pd(&[_mm_cmpord_sd(&[(l.v220 as i64), (l.v220 as i64)]), (l.v220 as i64)]));
            return Some(635);
        }
        632 => {
            return Some(633);
        }
        633 => {
            l.v207 = 0_i64;
            return Some(if ((l.v205 as i64) == 5_i64) { 634 } else { 645 });
        }
        634 => {
            let _ = (l.s, 0_i64);
            return Some(635);
        }
        635 => {
            let _ = (((l.v222 as i64).wrapping_add(0_i64)), sub_a32770(&[(l.v204.wrapping_add(128_i64))]));
            l.v207 = ((_mm_cmpord_sd(&[(l.v222 as i64), (l.v222 as i64)]).wrapping_add(0_i64)) & ((l.v222 as i64).wrapping_add(0_i64)));
            return Some(if ((l.v205 as i64) < 7_i64) { 636 } else { 637 });
        }
        636 => {
            l.v312 = (0_i64 as i8);
            return Some(638);
        }
        637 => {
            l.v362 = l.v207;
            let _ = (((l.v222 as i64).wrapping_add(0_i64)), sub_a32770(&[(l.v204.wrapping_add(192_i64))]));
            l.v207 = l.v362;
            l.v312 = (1_i64 as i8);
            return Some(638);
        }
        638 => {
            l.v221 = (l.s.wrapping_add(0_i64));
            return Some(if (((l.v312 as i64) & 1_i64) != 0_i64) { 639 } else { 642 });
        }
        639 => {
            return Some(640);
        }
        _ => None,
    }
}

// split-helper 17/24 | addr=0x7f3ae0 | source=crates/kr-app/src/play/mod.rs:617 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7f3ae0_part16(l: &mut Locals7F3AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8292f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_afdcf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e17207 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        640 => {
            let _ = ((l.v353.wrapping_add(51096_i64)), l.v221);
            let _ = ((l.v353.wrapping_add(51088_i64)), l.v207);
            let _ = ((l.v353.wrapping_add(51104_i64)), ((l.v222 as i64).wrapping_add(0_i64)));
            return Some(650);
        }
        641 => {
            return Some(642);
        }
        642 => {
            return Some(643);
        }
        643 => {
            let _ = (((l.v222 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            return Some(640);
        }
        644 => {
            return Some(645);
        }
        645 => {
            return Some(646);
        }
        646 => {
            return Some(647);
        }
        647 => {
            l.v221 = 0_i64;
            return Some(643);
        }
        648 => {
            return Some(649);
        }
        649 => {
            return Some(650);
        }
        650 => {
            let _ = ((l.v353.wrapping_add(31784_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(31816_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(31824_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(31856_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(54489_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(50968_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(54440_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(53704_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(54408_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(54424_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(31776_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(31768_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(31760_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(31752_i64)), 0_i64);
            l.v223 = ((l.v179.wrapping_add(536_i64)) as f64);
            return Some(if ((l.v223 as i64) == ((0.0_f64).to_bits() as i64)) { 651 } else { 652 });
        }
        651 => {
            l.v223 = (((160.0_f64).to_bits() as i64) as f64);
            return Some(652);
        }
        652 => {
            l.v224 = l.v369;
            return Some(if ((l.v179.wrapping_add(528_i64)) == 0_i64) { 653 } else { 654 });
        }
        653 => {
            l.v223 = (((160.0_f64).to_bits() as i64) as f64);
            return Some(654);
        }
        654 => {
            let _ = ((l.v353.wrapping_add(51888_i64)), (l.v223 as i64));
            let _ = ((l.v353.wrapping_add(52532_i64)), 0_i64);
            let _ = sub_8292f0(&[l.v353, 0_i64, (l.v223 as i64), ((160.0_f64).to_bits() as i64)]);
            l.v46 = (-9223372036854775808_i64 as u64);
            l.v226 = (((l.v224.wrapping_add(47_i64)) ^ -9223372036854775808_i64) as u64);
            return Some(if ((l.v226 as i64) == 4_i64) { 655 } else { 656 });
        }
        655 => {
            l.v227 = ((l.v224.wrapping_add(48_i64)) as f64);
            return Some(665);
        }
        656 => {
            return Some(if ((l.v226 as i64) == 3_i64) { 657 } else { 658 });
        }
        657 => {
            let _ = (((l.v225 as i64).wrapping_add(0_i64)), (l.v224.wrapping_add(96_i64)));
            l.v227 = ((l.v225 as i64) as f64);
            return Some(664);
        }
        658 => {
            l.v227 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v226 as i64) == 2_i64) { 659 } else { 663 });
        }
        659 => {
            l.v228 = ((l.v224.wrapping_add(49_i64)) as u64);
            return Some(if ((l.v224.wrapping_add(384_i64)) != 0_i64) { 660 } else { 661 });
        }
        660 => {
            l.v227 = ((l.v228 as i64) as f64);
            return Some(662);
        }
        661 => {
            l.v225 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v228 as i64), 0_i64]), 0_i64]) as i128);
            l.v227 = (((_mm_unpackhi_pd(&[(l.v225 as i64), (l.v225 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v225 as i64).wrapping_add(0_i64)))) as f64);
            return Some(662);
        }
        662 => {
            return Some(663);
        }
        663 => {
            return Some(664);
        }
        664 => {
            return Some(665);
        }
        665 => {
            let _ = ((l.v353.wrapping_add(57192_i64)), (l.v227 as i64));
            let _ = ((l.v353.wrapping_add(57407_i64)), 0_i64);
            l.v229 = ((l.v353.wrapping_add(57440_i64)) as i32);
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v353.wrapping_add(36224_i64))]); 0_i64 });
            let _ = ((l.v353.wrapping_add(34088_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(34090_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(34097_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(34091_i64)), (l.v353.wrapping_add(36436_i64)));
            let _ = ((l.v353.wrapping_add(34095_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(36441_i64)), 257_i64);
            let _ = ((l.v353.wrapping_add(36443_i64)), 1_i64);
            return Some(if ((l.v229 as i64) == 2_i64) { 666 } else { 667 });
        }
        666 => {
            let _ = sub_e17207(&[(l.v353.wrapping_add(19232_i64)), l.v200, l.v375, 0_i64, 1_i64, ((l.v225 as i64).wrapping_add(0_i64)), (l.v227 as i64)]);
            return Some(667);
        }
        667 => {
            let _ = sub_afdcf0(&[(l.v353.wrapping_add(43712_i64)), 0_i64]);
            l.v231 = (((l.v224.wrapping_add(158_i64)) ^ -9223372036854775808_i64) as u64);
            return Some(match (l.v231 as i64) {
                0_i64 => 669, /* unrecovered variant at 0x7f3ae0 */
                _ => 679, /* unrecovered default arm at 0x7f3ae0 */
            });
        }
        668 => {
            return Some(669);
        }
        669 => {
            l.v230 = ((l.v224.wrapping_add(159_i64)) as i128);
            return Some(677);
        }
        670 => {
            return Some(671);
        }
        671 => {
            l.v230 = (0_i64 as i128);
            let _ = (((l.v230 as i64).wrapping_add(0_i64)), (l.v224.wrapping_add(318_i64)));
            return Some(677);
        }
        672 => {
            return Some(673);
        }
        673 => {
            l.v232 = ((l.v224.wrapping_add(160_i64)) as u64);
            return Some(if ((l.v224.wrapping_add(1272_i64)) != 0_i64) { 674 } else { 675 });
        }
        674 => {
            l.v230 = (0_i64 as i128);
            let _ = (((l.v230 as i64).wrapping_add(0_i64)), (l.v232 as i64));
            return Some(676);
        }
        675 => {
            l.v233 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v232 as i64), 0_i64]), 0_i64]) as i128);
            l.v230 = (_mm_unpackhi_pd(&[(l.v233 as i64), (l.v233 as i64)]) as i128);
            let _ = (((l.v230 as i64).wrapping_add(0_i64)), (((l.v230 as i64).wrapping_add(0_i64)).wrapping_add(((l.v233 as i64).wrapping_add(0_i64)))));
            return Some(676);
        }
        676 => {
            return Some(677);
        }
        677 => {
            l.v46 = (0_i64 as u64);
            return Some(681);
        }
        678 => {
            return Some(679);
        }
        679 => {
            l.v46 = ((((((l.v46 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            return Some(681);
        }
        _ => None,
    }
}

// split-helper 18/24 | addr=0x7f3ae0 | source=crates/kr-app/src/play/mod.rs:617 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7f3ae0_part17(l: &mut Locals7F3AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7f7960 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a53 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab653 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        680 => {
            return Some(681);
        }
        681 => {
            let _ = ((((l.s.wrapping_add(0_i64)) as u8) as i64), (l.v353.wrapping_add(43701_i64)));
            l.v370 = l.v409;
            l.v234 = (l.size as i64);
            l.v375 = (l.v353.wrapping_add(25504_i64));
            l.v383 = ((l.v230 as i64) as i128);
            l.v374 = (l.v353.wrapping_add(25512_i64));
            l.v235 = ((if (((l.v230 as i64).wrapping_add(0_i64)) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = ((l.v363.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v363.wrapping_add(2_i64)), 0_i64);
            l.v236 = malloc(&[9_i64]);
            return Some(if (l.v236 == 0_i64) { 682 } else { 684 });
        }
        682 => {
            return Some(117);
        }
        683 => {
            return Some(684);
        }
        684 => {
            l.v237 = l.v236;
            l.v46 = ((((((l.v46 as i64) >> 8) << 8) | ((((l.v235 as i64) | (l.v46 as i64)) as u8) as i64))) as u64);
            let _ = (l.v236, 7881694482296693090_i64);
            let _ = ((l.v236.wrapping_add(8_i64)), 101_i64);
            l.v238 = ((if (l.v234 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v239 = (l.v234 as u64);
            return Some(if (l.v234 < 0_i64) { 685 } else { 686 });
        }
        685 => {
            let _ = sub_16c973(&[0_i64, l.v234]);
            return Some(686);
        }
        686 => {
            l.v373 = (((((l.v373 as i64) >> 32) << 32) | (((l.v46 as i64) as u32) as i64)));
            l.v372 = ((l.v239 as i64) as u64);
            return Some(if ((l.v238 as i64) != 0_i64) { 687 } else { 689 });
        }
        687 => {
            let _ = ((((l.ptr.wrapping_add(0_i64)) as u8) as i64), 3_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            l.v387 = (1_i64 as i128);
            return Some(695);
        }
        688 => {
            return Some(689);
        }
        689 => {
            l.v46 = ((l.v239 as i64) as u64);
            l.v240 = malloc(&[(l.v239 as i64)]);
            return Some(if (l.v240 == 0_i64) { 690 } else { 693 });
        }
        690 => {
            return Some(691);
        }
        691 => {
            l.v344 = (sub_16c973(&[1_i64, (l.v46 as i64)]) as f64);
            l._ret = sub_7f7960(&[(l.v344 as i64)]);
            return None;
        }
        692 => {
            return Some(693);
        }
        693 => {
            l.v241 = l.v240;
            let _ = memcpy(&[l.v240, l.v370, (l.v46 as i64)]);
            l.v242 = (l.v363.wrapping_add(0_i64));
            let _ = ((((l.ptr.wrapping_add(0_i64)) as u8) as i64), 3_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), (l.v46 as i64));
            let _ = ((l.v387 as i64), l.v241);
            let _ = (((l.v387 as i64).wrapping_add(1_i64)), (l.v46 as i64));
            return Some(if ((l.v363.wrapping_add(0_i64)) == 0_i64) { 694 } else { 697 });
        }
        694 => {
            return Some(695);
        }
        695 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 9_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v237);
            let _ = ((0_i64.wrapping_add(2_i64)), 9_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), l.v363);
            l.v251 = 4_i64;
            l.v252 = 0_i64;
            return Some(726);
        }
        696 => {
            return Some(697);
        }
        697 => {
            l.v350 = (l.v363.wrapping_add(1_i64));
            return Some(698);
        }
        698 => {
            return Some(if (2_i64 != 0_i64) { 699 } else { 725 });
        }
        699 => {
            l.v243 = ((l.v242.wrapping_add(360_i64)) as u64);
            l.v358 = l.v242;
            l.v368 = (l.v242.wrapping_add(626_i64));
            l.v244 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v368))));
            l.v245 = -1_i64;
            return Some(700);
        }
        700 => {
            return Some(if (l.v244 == 0_i64) { 701 } else { 703 });
        }
        701 => {
            l.v245 = l.v368;
            return Some(720);
        }
        702 => {
            return Some(703);
        }
        703 => {
            l.v46 = (((l.v243 as i64).wrapping_add(24_i64)) as u64);
            l.v246 = (((l.v243 as i64).wrapping_add(16_i64)) as u64);
            l.v247 = (((l.v246 as i64).wrapping_sub(9_i64)) as u64);
            return Some(if ((l.v246 as i64) >= 9_i64) { 704 } else { 705 });
        }
        704 => {
            l.v246 = (9_i64 as u64);
            return Some(705);
        }
        705 => {
            l.v248 = ((l.v247 as i64).wrapping_neg());
            l.v249 = (memcmp(&[l.v237, ((l.v243 as i64).wrapping_add(8_i64)), (l.v246 as i64)]) as i32);
            return Some(if ((l.v249 as i64) != 0_i64) { 706 } else { 707 });
        }
        706 => {
            l.v248 = (l.v249 as i64);
            return Some(707);
        }
        707 => {
            l.v250 = (((if (l.v248 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v248 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v245 = (l.v245 as i64).wrapping_add(1_i64) as i64;
            l.v244 = (l.v244 as i64).wrapping_sub(24_i64);
            l.v243 = ((l.v46 as i64) as u64);
            return Some(if ((l.v250 as i64) == 1_i64) { 700 } else { 708 });
        }
        708 => {
            return Some(if ((l.v250 as i64) == 0_i64) { 709 } else { 719 });
        }
        709 => {
            l.v46 = (l.v358 as u64);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v358);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v350);
            let _ = ((0_i64.wrapping_add(3_i64)), l.v245);
            let _ = ((l.v390 as i64), l.v363);
            let _ = ((0_i64.wrapping_add(0_i64)), -1_i64);
            let _ = free(&[l.v237]);
            l.v301 = (32_i64.wrapping_mul(l.v245));
            l.v302 = ((l.v358.wrapping_add(l.v301)) as i128);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v358.wrapping_add((l.v301.wrapping_add(16_i64)))));
            let _ = (0_i64, (l.v302 as i64));
            l.v303 = ((l.v387 as i64) as i128);
            let _ = ((l.v358.wrapping_add(l.v301)), l.ptr);
            let _ = ((l.v358.wrapping_add((l.v301.wrapping_add(16_i64)))), (l.v303 as i64));
            l.v5 = l.v353;
            return Some(if (((0_i64.wrapping_add(0_i64)) != 255_i64) && ((0_i64.wrapping_add(0_i64)) >= 3_i64)) { 710 } else { 717 });
        }
        710 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) == 3_i64) { 711 } else { 712 });
        }
        711 => {
            let _ = sub_3f795d(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            return Some(716);
        }
        712 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) == 4_i64) { 713 } else { 714 });
        }
        713 => {
            let _ = sub_cd6a53(&[(0_i64.wrapping_add(1_i64))]);
            return Some(715);
        }
        714 => {
            let _ = sub_eab653(&[(0_i64.wrapping_add(1_i64))]);
            return Some(715);
        }
        715 => {
            return Some(716);
        }
        716 => {
            return Some(717);
        }
        717 => {
            return Some(727);
        }
        718 => {
            return Some(719);
        }
        719 => {
            return Some(720);
        }
        _ => None,
    }
}

// split-helper 19/24 | addr=0x7f3ae0 | source=crates/kr-app/src/play/mod.rs:617 | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7f3ae0_part18(l: &mut Locals7F3AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a53 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab653 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaf5da = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        720 => {
            return Some(if (l.v350 != 0_i64) { 721 } else { 723 });
        }
        721 => {
            l.v350 = (l.v350 as i64).wrapping_sub(1_i64) as i64;
            l.v242 = (l.v358.wrapping_add(((8_i64.wrapping_mul(l.v245)).wrapping_add(632_i64))));
            return Some(698);
        }
        722 => {
            return Some(723);
        }
        723 => {
            return Some(725);
        }
        724 => {
            return Some(698);
        }
        725 => {
            l.v390 = (l.v358 as i128);
            let _ = ((l.v391 as i64), l.v245);
            let _ = ((0_i64.wrapping_add(0_i64)), 9_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v237);
            let _ = ((0_i64.wrapping_add(2_i64)), 9_i64);
            l.v252 = l.v363;
            l.v251 = 3_i64;
            l.v5 = l.v353;
            return Some(726);
        }
        726 => {
            let _ = ((0_i64.wrapping_add(l.v251)), l.v252);
            let _ = sub_eaf5da(&[0_i64, 0_i64, l.ptr]);
            return Some(727);
        }
        727 => {
            l.v253 = malloc(&[10_i64]);
            return Some(if (l.v253 == 0_i64) { 728 } else { 730 });
        }
        728 => {
            return Some(118);
        }
        729 => {
            return Some(730);
        }
        730 => {
            l.v254 = l.v253;
            let _ = qmemcpy(&[l.v253, ("match_rank".as_ptr() as i64), 10_i64]);
            l.v255 = malloc(&[10_i64]);
            return Some(if (l.v255 == 0_i64) { 731 } else { 733 });
        }
        731 => {
            return Some(118);
        }
        732 => {
            return Some(733);
        }
        733 => {
            let _ = qmemcpy(&[l.v255, ("non-ranked".as_ptr() as i64), 10_i64]);
            let _ = ((((l.ptr.wrapping_add(0_i64)) as u8) as i64), 3_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v387 as i64), l.v255);
            let _ = (((l.v387 as i64).wrapping_add(1_i64)), 10_i64);
            l.v256 = (l.v363.wrapping_add(0_i64));
            return Some(if ((l.v363.wrapping_add(0_i64)) != 0_i64) { 734 } else { 763 });
        }
        734 => {
            l.v351 = (l.v363.wrapping_add(1_i64));
            return Some(735);
        }
        735 => {
            return Some(if (2_i64 != 0_i64) { 736 } else { 762 });
        }
        736 => {
            l.v257 = (l.v256.wrapping_add(360_i64));
            l.v359 = l.v256;
            l.v368 = (l.v256.wrapping_add(626_i64));
            l.v46 = ((3_i64.wrapping_mul((8_i64.wrapping_mul(l.v368)))) as u64);
            l.v258 = -1_i64;
            return Some(737);
        }
        737 => {
            return Some(if ((l.v46 as i64) == 0_i64) { 738 } else { 740 });
        }
        738 => {
            l.v258 = l.v368;
            return Some(757);
        }
        739 => {
            return Some(740);
        }
        740 => {
            l.v259 = (l.v257.wrapping_add(24_i64));
            l.v260 = ((l.v257.wrapping_add(16_i64)) as u64);
            l.v261 = (((l.v260 as i64).wrapping_sub(10_i64)) as u64);
            return Some(if ((l.v260 as i64) >= 10_i64) { 741 } else { 742 });
        }
        741 => {
            l.v260 = (10_i64 as u64);
            return Some(742);
        }
        742 => {
            l.v262 = ((l.v261 as i64).wrapping_neg());
            l.v263 = (memcmp(&[l.v254, (l.v257.wrapping_add(8_i64)), (l.v260 as i64)]) as i32);
            return Some(if ((l.v263 as i64) != 0_i64) { 743 } else { 744 });
        }
        743 => {
            l.v262 = (l.v263 as i64);
            return Some(744);
        }
        744 => {
            l.v264 = (((if (l.v262 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v262 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v258 = (l.v258 as i64).wrapping_add(1_i64) as i64;
            l.v46 = ((l.v46 as i64).wrapping_sub(24_i64) as u64);
            l.v257 = l.v259;
            return Some(if ((l.v264 as i64) == 1_i64) { 737 } else { 745 });
        }
        745 => {
            return Some(if ((l.v264 as i64) == 0_i64) { 746 } else { 756 });
        }
        746 => {
            let _ = ((0_i64.wrapping_add(1_i64)), l.v359);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v351);
            let _ = ((0_i64.wrapping_add(3_i64)), l.v258);
            let _ = ((l.v390 as i64), l.v363);
            let _ = ((0_i64.wrapping_add(0_i64)), -1_i64);
            let _ = free(&[l.v254]);
            l.v272 = (32_i64.wrapping_mul(l.v258));
            l.v273 = ((l.v359.wrapping_add(l.v272)) as i128);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v359.wrapping_add((l.v272.wrapping_add(16_i64)))));
            let _ = (0_i64, (l.v273 as i64));
            l.v274 = ((l.v387 as i64) as i128);
            let _ = ((l.v359.wrapping_add(l.v272)), l.ptr);
            let _ = ((l.v359.wrapping_add((l.v272.wrapping_add(16_i64)))), (l.v274 as i64));
            l.v5 = l.v353;
            return Some(if (((0_i64.wrapping_add(0_i64)) != 255_i64) && ((0_i64.wrapping_add(0_i64)) >= 3_i64)) { 747 } else { 754 });
        }
        747 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) == 3_i64) { 748 } else { 749 });
        }
        748 => {
            let _ = sub_3f795d(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            return Some(753);
        }
        749 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) == 4_i64) { 750 } else { 751 });
        }
        750 => {
            let _ = sub_cd6a53(&[(0_i64.wrapping_add(1_i64))]);
            return Some(752);
        }
        751 => {
            let _ = sub_eab653(&[(0_i64.wrapping_add(1_i64))]);
            return Some(752);
        }
        752 => {
            return Some(753);
        }
        753 => {
            return Some(754);
        }
        754 => {
            return Some(765);
        }
        755 => {
            return Some(756);
        }
        756 => {
            return Some(757);
        }
        757 => {
            l.v265 = l.v363;
            return Some(if (l.v351 != 0_i64) { 758 } else { 760 });
        }
        758 => {
            l.v351 = (l.v351 as i64).wrapping_sub(1_i64) as i64;
            l.v256 = (l.v359.wrapping_add(((8_i64.wrapping_mul(l.v258)).wrapping_add(632_i64))));
            return Some(735);
        }
        759 => {
            return Some(760);
        }
        _ => None,
    }
}

// split-helper 20/24 | addr=0x7f3ae0 | source=crates/kr-app/src/play/mod.rs:617 | blocks=760..800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7f3ae0_part19(l: &mut Locals7F3AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1776f90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a53 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab653 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaf5da = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        760 => {
            return Some(762);
        }
        761 => {
            return Some(735);
        }
        762 => {
            l.v390 = (l.v359 as i128);
            let _ = ((l.v391 as i64), l.v258);
            let _ = ((0_i64.wrapping_add(0_i64)), 10_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v254);
            let _ = ((0_i64.wrapping_add(2_i64)), 10_i64);
            l.v275 = 3_i64;
            l.v5 = l.v353;
            return Some(764);
        }
        763 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 10_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v254);
            let _ = ((0_i64.wrapping_add(2_i64)), 10_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), l.v363);
            l.v275 = 4_i64;
            l.v265 = 0_i64;
            return Some(764);
        }
        764 => {
            let _ = ((0_i64.wrapping_add(l.v275)), l.v265);
            let _ = sub_eaf5da(&[0_i64, 0_i64, l.ptr]);
            return Some(765);
        }
        765 => {
            l.v276 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (((((l.s.wrapping_add(0_i64)) as u8) as i64) | l.v373) == 0_i64) { 766 } else { 767 });
        }
        766 => {
            l.v276 = (sub_1fa22b0(&[l.v268, l.v269, l.v266, l.v267, l.v270, l.v271, ({ let _d = ((1000.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { ((l.v383 as i64).wrapping_add(0_i64)).wrapping_div(_d) } })]) as f64);
            return Some(767);
        }
        767 => {
            l.v360 = ((l.v276 as i64) as f64);
            l.v277 = malloc(&[17_i64]);
            return Some(if (l.v277 == 0_i64) { 768 } else { 770 });
        }
        768 => {
            return Some(119);
        }
        769 => {
            return Some(770);
        }
        770 => {
            l.v278 = l.v277;
            let _ = qmemcpy(&[l.v277, ("game_seconds_left".as_ptr() as i64), 17_i64]);
            l.v279 = ((l.v360 as i64) as f64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            return Some(if ((((l.v360 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) { 771 } else { 772 });
        }
        771 => {
            l.v280 = (0_i64 as i8);
            return Some(773);
        }
        772 => {
            let _ = sub_1776f90(&[0_i64]);
            l.v279 = ((l.v360 as i64) as f64);
            l.v280 = (2_i64 as i8);
            return Some(773);
        }
        773 => {
            let _ = ((((l.ptr.wrapping_add(0_i64)) as u8) as i64), (l.v280 as i64));
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v387 as i64), (l.v279 as i64));
            l.v281 = (l.v363.wrapping_add(0_i64));
            return Some(if ((l.v363.wrapping_add(0_i64)) != 0_i64) { 774 } else { 803 });
        }
        774 => {
            l.v352 = (l.v363.wrapping_add(1_i64));
            return Some(775);
        }
        775 => {
            return Some(if (2_i64 != 0_i64) { 776 } else { 802 });
        }
        776 => {
            l.v282 = (l.v281.wrapping_add(360_i64));
            l.v361 = l.v281;
            let _ = (((l.v383 as i64).wrapping_add(0_i64)), (l.v281.wrapping_add(626_i64)));
            l.v283 = (3_i64.wrapping_mul((8_i64.wrapping_mul(((((l.v383 as i64).wrapping_add(0_i64)) as u32) as i64)))));
            l.v284 = -1_i64;
            return Some(777);
        }
        777 => {
            return Some(if (l.v283 == 0_i64) { 778 } else { 780 });
        }
        778 => {
            l.v284 = ((l.v383 as i64).wrapping_add(0_i64));
            return Some(797);
        }
        779 => {
            return Some(780);
        }
        780 => {
            l.v285 = (l.v282.wrapping_add(24_i64));
            l.v286 = ((l.v282.wrapping_add(16_i64)) as u64);
            l.v287 = (((l.v286 as i64).wrapping_sub(17_i64)) as u64);
            return Some(if ((l.v286 as i64) >= 17_i64) { 781 } else { 782 });
        }
        781 => {
            l.v286 = (17_i64 as u64);
            return Some(782);
        }
        782 => {
            l.v288 = ((l.v287 as i64).wrapping_neg());
            l.v289 = (memcmp(&[l.v278, (l.v282.wrapping_add(8_i64)), (l.v286 as i64)]) as i32);
            return Some(if ((l.v289 as i64) != 0_i64) { 783 } else { 784 });
        }
        783 => {
            l.v288 = (l.v289 as i64);
            return Some(784);
        }
        784 => {
            l.v290 = (((if (l.v288 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v288 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v284 = (l.v284 as i64).wrapping_add(1_i64) as i64;
            l.v283 = (l.v283 as i64).wrapping_sub(24_i64);
            l.v282 = l.v285;
            return Some(if ((l.v290 as i64) == 1_i64) { 777 } else { 785 });
        }
        785 => {
            return Some(if ((l.v290 as i64) == 0_i64) { 786 } else { 796 });
        }
        786 => {
            let _ = ((0_i64.wrapping_add(1_i64)), l.v361);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v352);
            let _ = ((0_i64.wrapping_add(3_i64)), l.v284);
            let _ = ((l.v390 as i64), l.v363);
            let _ = ((0_i64.wrapping_add(0_i64)), -1_i64);
            let _ = free(&[l.v278]);
            l.v291 = (32_i64.wrapping_mul(l.v284));
            l.v292 = ((l.v361.wrapping_add(l.v291)) as i128);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v361.wrapping_add((l.v291.wrapping_add(16_i64)))));
            let _ = (0_i64, (l.v292 as i64));
            l.v293 = ((l.v387 as i64) as i128);
            let _ = ((l.v361.wrapping_add(l.v291)), l.ptr);
            let _ = ((l.v361.wrapping_add((l.v291.wrapping_add(16_i64)))), (l.v293 as i64));
            l.v5 = l.v353;
            return Some(if (((0_i64.wrapping_add(0_i64)) != 255_i64) && ((0_i64.wrapping_add(0_i64)) >= 3_i64)) { 787 } else { 794 });
        }
        787 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) == 3_i64) { 788 } else { 789 });
        }
        788 => {
            let _ = sub_3f795d(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            return Some(793);
        }
        789 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) == 4_i64) { 790 } else { 791 });
        }
        790 => {
            let _ = sub_cd6a53(&[(0_i64.wrapping_add(1_i64))]);
            return Some(792);
        }
        791 => {
            let _ = sub_eab653(&[(0_i64.wrapping_add(1_i64))]);
            return Some(792);
        }
        792 => {
            return Some(793);
        }
        793 => {
            return Some(794);
        }
        794 => {
            return Some(805);
        }
        795 => {
            return Some(796);
        }
        796 => {
            return Some(797);
        }
        797 => {
            l.v5 = l.v353;
            return Some(if (l.v352 != 0_i64) { 798 } else { 800 });
        }
        798 => {
            l.v352 = (l.v352 as i64).wrapping_sub(1_i64) as i64;
            l.v281 = (l.v361.wrapping_add(((8_i64.wrapping_mul(l.v284)).wrapping_add(632_i64))));
            return Some(775);
        }
        799 => {
            return Some(800);
        }
        _ => None,
    }
}

// split-helper 21/24 | addr=0x7f3ae0 | source=crates/kr-app/src/play/mod.rs:617 | blocks=800..840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7f3ae0_part20(l: &mut Locals7F3AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_18c310 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_21d450 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8740a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a63130 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab653 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaf5da = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        800 => {
            return Some(802);
        }
        801 => {
            return Some(775);
        }
        802 => {
            l.v390 = (l.v361 as i128);
            let _ = ((l.v391 as i64), l.v284);
            let _ = ((0_i64.wrapping_add(0_i64)), 17_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v278);
            let _ = ((0_i64.wrapping_add(2_i64)), 17_i64);
            l.v295 = l.v363;
            l.v294 = 3_i64;
            return Some(804);
        }
        803 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 17_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v278);
            let _ = ((0_i64.wrapping_add(2_i64)), 17_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), l.v363);
            l.v294 = 4_i64;
            l.v295 = 0_i64;
            return Some(804);
        }
        804 => {
            let _ = ((0_i64.wrapping_add(l.v294)), l.v295);
            let _ = sub_eaf5da(&[0_i64, 0_i64, l.ptr]);
            return Some(805);
        }
        805 => {
            l.v296 = ((l.v372 as i64) as u64);
            l.v297 = ((if ((l.v372 as i64) != 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = qmemcpy(&[((0_i64.wrapping_add(1_i64)).wrapping_add(3_i64)), l.v363, 24_i64]);
            let _ = ((0_i64.wrapping_add(0_i64)), 5_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v363.wrapping_add(1_i64)));
            let _ = ({ let _ = l.v375; ({ let _ = 0_i64; ({ let _ = 18_i64; 0_i64 }) }) });
            let _ = sub_eab653(&[(0_i64.wrapping_add(1_i64))]);
            let _ = sub_8740a0(&[l.v5]);
            return Some(if (((l.v297 as i64) & (l.s.wrapping_add(0_i64))) == 0_i64) { 806 } else { 808 });
        }
        806 => {
            return Some(824);
        }
        807 => {
            return Some(808);
        }
        808 => {
            let _ = sub_a63130(&[0_i64, l.v370, (l.v296 as i64)]);
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, l.ptr]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 809 } else { 810 });
        }
        809 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(810);
        }
        810 => {
            l.v131 = (0_i64.wrapping_add(2_i64));
            return Some(if ((0_i64.wrapping_add(2_i64)) < 0_i64) { 811 } else { 813 });
        }
        811 => {
            return Some(812);
        }
        812 => {
            let _ = sub_16c9a0(&[l.v44, (l.v45 as i64), (l.v52 as i64)]);
            return Some(813);
        }
        813 => {
            l.v298 = (0_i64 as i128);
            return Some(if ((0_i64.wrapping_add(2_i64)) != 0_i64) { 814 } else { 818 });
        }
        814 => {
            l.v299 = sub_308640(&[(0_i64.wrapping_add(2_i64)), 1_i64]);
            return Some(if (l.v299 == 0_i64) { 815 } else { 817 });
        }
        815 => {
            return Some(532);
        }
        816 => {
            return Some(817);
        }
        817 => {
            l.v300 = l.v299;
            let _ = memcpy(&[l.v299, ((l.v298 as i64).wrapping_add(1_i64)), l.v131]);
            return Some(819);
        }
        818 => {
            l.v300 = 1_i64;
            return Some(819);
        }
        819 => {
            l.v304 = (l.v365 as i64);
            l.v305 = ((l.v365 as i64).wrapping_add(1160_i64));
            return Some(if (l.v305 == ((l.v365 as i64).wrapping_add(1144_i64))) { 820 } else { 821 });
        }
        820 => {
            let _ = sub_18c310(&[((l.v365 as i64).wrapping_add(1144_i64))]);
            l.v304 = (l.v365 as i64);
            return Some(821);
        }
        821 => {
            l.v306 = (l.v304.wrapping_add(1152_i64));
            l.v307 = (l.v305.wrapping_shl((6_i64 as u32)));
            let _ = ((l.v306.wrapping_add(l.v307)), -9223372036854775802_i64);
            let _ = ((l.v306.wrapping_add((l.v307.wrapping_add(8_i64)))), l.v131);
            let _ = ((l.v306.wrapping_add((l.v307.wrapping_add(16_i64)))), l.v300);
            let _ = ((l.v306.wrapping_add((l.v307.wrapping_add(24_i64)))), l.v131);
            let _ = ((l.v304.wrapping_add(1160_i64)), (l.v305.wrapping_add(1_i64)));
            l.v5 = l.v353;
            return Some(if ((l.v298 as i64) != 0_i64) { 822 } else { 823 });
        }
        822 => {
            let _ = free(&[((l.v298 as i64).wrapping_add(1_i64))]);
            return Some(823);
        }
        823 => {
            return Some(824);
        }
        824 => {
            return Some(if ((l.v5.wrapping_add(57435_i64)) == 1_i64) { 825 } else { 829 });
        }
        825 => {
            l.v212 = ((if ((l.v5.wrapping_add(57433_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = ((l.v5.wrapping_add(57433_i64)), 0_i64);
            return Some(if (!((l.v212 as i64) != 0_i64)) { 826 } else { 828 });
        }
        826 => {
            let _ = ((l.v5.wrapping_add(57438_i64)), 2_i64);
            return Some(844);
        }
        827 => {
            return Some(828);
        }
        828 => {
            return Some(829);
        }
        829 => {
            return Some(if ((l.v5.wrapping_add(12073_i64)) != 0_i64) { 830 } else { 843 });
        }
        830 => {
            let _ = ((l.v5.wrapping_add(57408_i64)), 0_i64);
            let _ = ((l.v5.wrapping_add(19728_i64)), 1_i64);
            let _ = ((l.v5.wrapping_add(19561_i64)), 0_i64);
            l.v308 = ((l.v5.wrapping_add(84480_i64)) as i8);
            let _ = ((l.v5.wrapping_add(50992_i64)), (l.v308 as i64));
            return Some(if ((l.v5.wrapping_add(52514_i64)) == 1_i64) { 831 } else { 832 });
        }
        831 => {
            let _ = ((l.v5.wrapping_add(52514_i64)), 0_i64);
            return Some(832);
        }
        832 => {
            let _ = ((l.v5.wrapping_add(52514_i64)), 1_i64);
            return Some(if (((l.v308 as i64) != 0_i64) || ((l.v5.wrapping_add(50993_i64)) != 0_i64)) { 833 } else { 842 });
        }
        833 => {
            l.v309 = (l.v5.wrapping_add(50960_i64));
            return Some(if (l.v309 != (l.v5.wrapping_add(50944_i64))) { 834 } else { 836 });
        }
        834 => {
            l.v310 = (l.v5.wrapping_add(50952_i64));
            let _ = ((l.v310.wrapping_add((32_i64.wrapping_mul(l.v309)))), 262_i64);
            l.v311 = (l.v309.wrapping_add(1_i64));
            let _ = ((l.v5.wrapping_add(50960_i64)), (l.v309.wrapping_add(1_i64)));
            return Some(838);
        }
        835 => {
            return Some(836);
        }
        836 => {
            let _ = sub_21d450(&[(l.v5.wrapping_add(50944_i64))]);
            l.v310 = (l.v5.wrapping_add(50952_i64));
            l.v311 = (l.v309.wrapping_add(1_i64));
            l.v212 = ((if ((l.v5.wrapping_add(52514_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = ((l.v310.wrapping_add((32_i64.wrapping_mul(l.v309)))), 262_i64);
            let _ = ((l.v5.wrapping_add(50960_i64)), (l.v309.wrapping_add(1_i64)));
            return Some(if (!((l.v212 as i64) != 0_i64)) { 837 } else { 841 });
        }
        837 => {
            return Some(838);
        }
        838 => {
            return Some(if (l.v311 == (l.v5.wrapping_add(50944_i64))) { 839 } else { 840 });
        }
        839 => {
            let _ = sub_21d450(&[(l.v5.wrapping_add(50944_i64))]);
            l.v310 = (l.v5.wrapping_add(50952_i64));
            return Some(840);
        }
        _ => None,
    }
}

// split-helper 22/24 | addr=0x7f3ae0 | source=crates/kr-app/src/play/mod.rs:617 | blocks=840..880
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7f3ae0_part21(l: &mut Locals7F3AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6e6820 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8719c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8a0ad0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        840 => {
            let _ = ((l.v310.wrapping_add((32_i64.wrapping_mul(l.v311)))), 7_i64);
            let _ = ((l.v5.wrapping_add(50960_i64)), (l.v309.wrapping_add(2_i64)));
            return Some(841);
        }
        841 => {
            return Some(842);
        }
        842 => {
            return Some(843);
        }
        843 => {
            return Some(844);
        }
        844 => {
            let _ = sub_6e6820(&[(l.v399 as i64)]);
            l.v345 = (0_i64 as i8);
            return Some(845);
        }
        845 => {
            l.v354 = (l.v5.wrapping_add(55448_i64));
            l.v13 = (l.v5.wrapping_add(55456_i64));
            l.v14 = (l.v5.wrapping_add(55464_i64));
            let _ = ((l.v5.wrapping_add(55448_i64)), 0_i64);
            let _ = ((l.v5.wrapping_add(55456_i64)), 8_i64);
            let _ = ((l.v5.wrapping_add(55464_i64)), 0_i64);
            l.v15 = (l.v13.wrapping_add((408_i64.wrapping_mul(l.v14))));
            let _ = ((l.s.wrapping_add(0_i64)), l.v13);
            return Some(if (l.v14 != 0_i64) { 846 } else { 853 });
        }
        846 => {
            l.v13 = ((l.s.wrapping_add(0_i64)).wrapping_add(408_i64));
            return Some(847);
        }
        847 => {
            return Some(if ((l.v13.wrapping_sub(408_i64)) != -1_i64) { 848 } else { 852 });
        }
        848 => {
            l.v16 = (l.v13.wrapping_sub(408_i64));
            l.v399 = ((((((l.v399 as i64) >> 8) << 8) | (((l.v13.wrapping_sub(408_i64)) as u8) as i64))) as i128);
            let _ = memcpy(&[((l.v399 as i64).wrapping_add(1_i64)), (l.v13.wrapping_sub(407_i64)), 407_i64]);
            let _ = sub_8a0ad0(&[l.v353, (l.v365 as i64), (l.v399 as i64), (l.v371 as i64)]);
            l.v13 = (l.v13 as i64).wrapping_add(408_i64);
            return Some(if ((l.v16.wrapping_add(408_i64)) == l.v15) { 849 } else { 851 });
        }
        849 => {
            return Some(858);
        }
        850 => {
            return Some(851);
        }
        851 => {
            return Some(847);
        }
        852 => {
            return Some(853);
        }
        853 => {
            return Some(if (l.v15 != l.v13) { 854 } else { 857 });
        }
        854 => {
            l.v17 = (({ let _d = 0_i64; if _d == 0 { 0_i64 } else { (l.v15.wrapping_sub(l.v13)).wrapping_div(_d) } }) as u64);
            return Some(855);
        }
        855 => {
            let _ = sub_8719c0(&[l.v13]);
            l.v13 = (l.v13 as i64).wrapping_add(408_i64);
            l.v17 = (l.v17 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v17 as i64) != 0_i64) { 855 } else { 856 });
        }
        856 => {
            return Some(857);
        }
        857 => {
            return Some(858);
        }
        858 => {
            l.v18 = l.v369;
            return Some(if (l.v354 != 0_i64) { 859 } else { 860 });
        }
        859 => {
            let _ = free(&[(l.s.wrapping_add(0_i64))]);
            return Some(860);
        }
        860 => {
            l.v19 = l.v353;
            l.v20 = l.v376;
            return Some(if (((l.v353.wrapping_add(83760_i64)) != 0_i64) || ((l.v353.wrapping_add(57440_i64)) == 2_i64)) { 861 } else { 863 });
        }
        861 => {
            return Some(923);
        }
        862 => {
            return Some(863);
        }
        863 => {
            l.v25 = (sub_b68380(&[l.v7]) as f64);
            l.v26 = (l.v353.wrapping_add(69488_i64));
            l.v27 = ((l.v353.wrapping_add(69480_i64)) as f64);
            l.v28 = ((0_i64.wrapping_add(l.v353)) as u64);
            let _ = ((l.v353.wrapping_add(69480_i64)), 0_i64);
            let _ = ((l.v353.wrapping_add(69488_i64)), 8_i64);
            let _ = ((0_i64.wrapping_add(l.v353)), 0_i64);
            l.v29 = (l.v353.wrapping_add(65032_i64));
            return Some(if ((if ((l.v28 as i64) as u64).overflowing_add(l.v29 as u64).1 { 1_i64 } else { 0_i64 }) != 0_i64) { 864 } else { 865 });
        }
        864 => {
            let _ = sub_172730(&[0_i64, 17_i64, 0_i64, l.v21, l.v23, l.v24]);
            return Some(865);
        }
        865 => {
            l.v30 = ((l.v353.wrapping_add(65008_i64)) as u64);
            return Some(if (((l.v28 as i64).wrapping_add(l.v29)) <= (l.v30 as i64)) { 866 } else { 867 });
        }
        866 => {
            l.v32 = ((l.v353.wrapping_add(65024_i64)) as u64);
            return Some(882);
        }
        867 => {
            return Some(if ((l.v28 as i64) > ((l.v30 as i64).wrapping_sub(l.v29))) { 868 } else { 876 });
        }
        868 => {
            l.v313 = ((l.v353.wrapping_add(65008_i64)) as u64);
            l.v314 = (l.v353.wrapping_add(65032_i64));
            l.v315 = ((l.v27 as i64) as f64);
            l.v365 = ((l.v25 as i64) as f64);
            let _ = sub_18ae00(&[(l.v353.wrapping_add(65008_i64)), l.v314, (l.v28 as i64), 8_i64, 64_i64]);
            l.v25 = ((l.v365 as i64) as f64);
            l.v27 = ((l.v315 as i64) as f64);
            l.v30 = ((l.v313 as i64) as u64);
            l.v31 = ((l.v353.wrapping_add(65008_i64)) as u64);
            l.v29 = (l.v353.wrapping_add(65032_i64));
            l.v316 = (((l.v313 as i64).wrapping_sub(l.v29)) as u64);
            l.v32 = ((l.v353.wrapping_add(65024_i64)) as u64);
            return Some(if ((l.v32 as i64) <= (l.v316 as i64)) { 869 } else { 871 });
        }
        869 => {
            return Some(880);
        }
        870 => {
            return Some(871);
        }
        871 => {
            return Some(872);
        }
        872 => {
            l.v365 = ((l.v25 as i64) as f64);
            l.v371 = ((l.v27 as i64) as f64);
            l.v33 = (((l.v30 as i64).wrapping_sub((l.v32 as i64))) as u64);
            l.v34 = ((l.v29.wrapping_sub(((l.v30 as i64).wrapping_sub((l.v32 as i64))))) as u64);
            return Some(if ((((l.v30 as i64).wrapping_sub((l.v32 as i64))) <= (l.v34 as i64)) || (((l.v31 as i64).wrapping_sub((l.v30 as i64))) < (l.v34 as i64))) { 873 } else { 874 });
        }
        873 => {
            l.v35 = (((l.v31 as i64).wrapping_sub((l.v33 as i64))) as u64);
            let _ = memmove(&[({ let _ = ((l.v353.wrapping_add(65016_i64)).wrapping_add((((l.v31 as i64).wrapping_sub((l.v33 as i64))).wrapping_shl((6_i64 as u32))))); ({ let _ = ((l.v353.wrapping_add(65016_i64)).wrapping_add(((l.v32 as i64).wrapping_shl((6_i64 as u32))))); ((l.v33 as i64).wrapping_shl((6_i64 as u32))) }) })]);
            let _ = ((l.v353.wrapping_add(65024_i64)), (l.v35 as i64));
            l.v30 = ((l.v31 as i64) as u64);
            l.v32 = ((l.v35 as i64) as u64);
            l.v19 = l.v353;
            return Some(875);
        }
        874 => {
            let _ = memcpy(&[({ let _ = ((l.v353.wrapping_add(65016_i64)).wrapping_add(((l.v30 as i64).wrapping_shl((6_i64 as u32))))); ({ let _ = (l.v353.wrapping_add(65016_i64)); ((l.v34 as i64).wrapping_shl((6_i64 as u32))) }) })]);
            l.v30 = ((l.v31 as i64) as u64);
            return Some(875);
        }
        875 => {
            l.v27 = ((l.v371 as i64) as f64);
            l.v25 = ((l.v365 as i64) as f64);
            return Some(881);
        }
        876 => {
            l.v31 = ((l.v353.wrapping_add(65008_i64)) as u64);
            l.v32 = ((l.v353.wrapping_add(65024_i64)) as u64);
            return Some(if ((l.v32 as i64) > ((l.v30 as i64).wrapping_sub(l.v29))) { 877 } else { 879 });
        }
        877 => {
            return Some(872);
        }
        878 => {
            return Some(879);
        }
        879 => {
            return Some(880);
        }
        _ => None,
    }
}

// split-helper 23/24 | addr=0x7f3ae0 | source=crates/kr-app/src/play/mod.rs:617 | blocks=880..920
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7f3ae0_part22(l: &mut Locals7F3AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BYTE8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        880 => {
            l.v30 = ((l.v31 as i64) as u64);
            return Some(881);
        }
        881 => {
            return Some(882);
        }
        882 => {
            l.v317 = ((56_i64.wrapping_mul((l.v28 as i64))) as u64);
            l.v318 = (0_i64 as u64);
            return Some(if (((l.v32 as i64).wrapping_add(l.v29)) >= (l.v30 as i64)) { 883 } else { 884 });
        }
        883 => {
            l.v318 = ((l.v30 as i64) as u64);
            return Some(884);
        }
        884 => {
            l.v319 = ((l.v32 as i64).wrapping_add((l.v29.wrapping_sub((l.v318 as i64)))));
            let _ = (((l.v320 as i64).wrapping_add(1_i64)), ((l.v30 as i64).wrapping_sub(l.v319)));
            return Some(if (((l.v30 as i64).wrapping_sub(l.v319)) >= (l.v28 as i64)) { 885 } else { 902 });
        }
        885 => {
            return Some(if ((l.v28 as i64) == 0_i64) { 886 } else { 888 });
        }
        886 => {
            l.v321 = 0_i64;
            return Some(893);
        }
        887 => {
            return Some(888);
        }
        888 => {
            l.v22 = (l.v19.wrapping_add(65016_i64));
            l.v319 = (l.v319 as i64).wrapping_shl(6_i64 as u32);
            l.v317 = ((l.v317 as i64).wrapping_sub(56_i64) as u64);
            l.v320 = ((2635249153387078803_i64.wrapping_mul(((l.v317 as i64).wrapping_shr((3_i64 as u32))))) as u128);
            return Some(if ((l.v317 as i64) >= 56_i64) { 889 } else { 899 });
        }
        889 => {
            l.v317 = ((l.v319.wrapping_add((l.v22.wrapping_add(72_i64)))) as u64);
            l.v321 = 0_i64;
            let _ = ((l.v320 as i64), l.v26);
            return Some(890);
        }
        890 => {
            l.v402 = ((l.v320 as i64).wrapping_add(48_i64));
            l.v330 = ((l.v320 as i64) as i128);
            l.v331 = (((l.v320 as i64).wrapping_add(16_i64)) as i128);
            l.v401 = (((l.v320 as i64).wrapping_add(32_i64)) as i128);
            l.v400 = ((l.v331 as i64) as i128);
            l.v399 = ((l.v330 as i64) as i128);
            let _ = (((l.v317 as i64).wrapping_sub(72_i64)), (l.v25 as i64));
            l.v332 = ((l.v400 as i64) as i128);
            l.v333 = ((l.v401 as i64) as i128);
            let _ = (((l.v317 as i64).wrapping_sub(64_i64)), (l.v399 as i64));
            let _ = (((l.v317 as i64).wrapping_sub(48_i64)), (l.v332 as i64));
            let _ = (((l.v317 as i64).wrapping_sub(32_i64)), (l.v333 as i64));
            let _ = (((l.v317 as i64).wrapping_sub(16_i64)), l.v402);
            l.v402 = ((l.v320 as i64).wrapping_add(104_i64));
            l.v334 = (((l.v320 as i64).wrapping_add(56_i64)) as i128);
            l.v335 = (((l.v320 as i64).wrapping_add(72_i64)) as i128);
            l.v401 = (((l.v320 as i64).wrapping_add(88_i64)) as i128);
            l.v400 = ((l.v335 as i64) as i128);
            l.v399 = ((l.v334 as i64) as i128);
            let _ = ((l.v320 as i64), ((l.v320 as i64).wrapping_add(112_i64)));
            let _ = (((l.v317 as i64).wrapping_sub(8_i64)), (l.v25 as i64));
            l.v336 = ((l.v400 as i64) as i128);
            l.v337 = ((l.v401 as i64) as i128);
            let _ = ((l.v317 as i64), (l.v399 as i64));
            let _ = (((l.v317 as i64).wrapping_add(16_i64)), (l.v336 as i64));
            let _ = (((l.v317 as i64).wrapping_add(32_i64)), (l.v337 as i64));
            let _ = (((l.v317 as i64).wrapping_add(48_i64)), l.v402);
            l.v321 = (l.v321 as i64).wrapping_add(2_i64);
            l.v317 = ((l.v317 as i64).wrapping_add(128_i64) as u64);
            return Some(if (((((l.v320 as i64).wrapping_add(1_i64)).wrapping_add(1_i64)) & -2_i64) != l.v321) { 890 } else { 891 });
        }
        891 => {
            return Some(if ((BYTE8(&[(l.v320 as i64)]) & 1_i64) != 0_i64) { 892 } else { 898 });
        }
        892 => {
            return Some(893);
        }
        893 => {
            return Some(if ((l.v27 as i64) != ((0.0_f64).to_bits() as i64)) { 894 } else { 896 });
        }
        894 => {
            return Some(918);
        }
        895 => {
            return Some(896);
        }
        896 => {
            return Some(919);
        }
        897 => {
            return Some(898);
        }
        898 => {
            return Some(900);
        }
        899 => {
            l.v321 = 0_i64;
            let _ = ((l.v320 as i64), l.v26);
            return Some(900);
        }
        900 => {
            l.v22 = (l.v22 as i64).wrapping_add(l.v319);
            l.v402 = ((l.v320 as i64).wrapping_add(48_i64));
            l.v338 = ((l.v320 as i64) as i128);
            l.v339 = (((l.v320 as i64).wrapping_add(16_i64)) as i128);
            l.v401 = (((l.v320 as i64).wrapping_add(32_i64)) as i128);
            l.v400 = ((l.v339 as i64) as i128);
            l.v399 = ((l.v338 as i64) as i128);
            l.v340 = (l.v321.wrapping_shl((6_i64 as u32)));
            let _ = ((l.v22.wrapping_add(l.v340)), (l.v25 as i64));
            l.v341 = ((l.v400 as i64) as i128);
            l.v342 = ((l.v401 as i64) as i128);
            let _ = ((l.v22.wrapping_add((l.v340.wrapping_add(8_i64)))), (l.v399 as i64));
            let _ = ((l.v22.wrapping_add((l.v340.wrapping_add(24_i64)))), (l.v341 as i64));
            let _ = ((l.v22.wrapping_add((l.v340.wrapping_add(40_i64)))), (l.v342 as i64));
            l.v319 = l.v402;
            let _ = ((l.v22.wrapping_add((l.v340.wrapping_add(56_i64)))), l.v402);
            l.v321 = (l.v321 as i64).wrapping_add(1_i64) as i64;
            return Some(893);
        }
        901 => {
            return Some(902);
        }
        902 => {
            let _ = ((l.v320 as i64), (l.v26.wrapping_add((l.v317 as i64))));
            return Some(if (((l.v320 as i64).wrapping_add(1_i64)) != 0_i64) { 903 } else { 909 });
        }
        903 => {
            let _ = (((l.v320 as i64).wrapping_add(1_i64)), ((l.v319.wrapping_shl((6_i64 as u32))).wrapping_add(((l.v19.wrapping_add(65016_i64)).wrapping_add(8_i64)))));
            l.v22 = ((l.v30 as i64).wrapping_add(((l.v318 as i64).wrapping_add(((!l.v29).wrapping_sub((l.v32 as i64)))))));
            l.v317 = ((l.v317 as i64).wrapping_sub(56_i64) as u64);
            l.v321 = 0_i64;
            l.v319 = l.v26;
            return Some(904);
        }
        904 => {
            l.v402 = (l.v319.wrapping_add(48_i64));
            l.v322 = (l.v319 as i128);
            l.v323 = ((l.v319.wrapping_add(16_i64)) as i128);
            l.v401 = ((l.v319.wrapping_add(32_i64)) as i128);
            l.v400 = ((l.v323 as i64) as i128);
            l.v399 = ((l.v322 as i64) as i128);
            l.v319 = (l.v319 as i64).wrapping_add(56_i64);
            let _ = ((((l.v320 as i64).wrapping_add(1_i64)).wrapping_sub(8_i64)), (l.v25 as i64));
            l.v324 = ((l.v400 as i64) as i128);
            l.v325 = ((l.v401 as i64) as i128);
            let _ = (((l.v320 as i64).wrapping_add(1_i64)), (l.v399 as i64));
            let _ = ((((l.v320 as i64).wrapping_add(1_i64)).wrapping_add(16_i64)), (l.v324 as i64));
            let _ = ((((l.v320 as i64).wrapping_add(1_i64)).wrapping_add(32_i64)), (l.v325 as i64));
            let _ = ((((l.v320 as i64).wrapping_add(1_i64)).wrapping_add(48_i64)), l.v402);
            l.v212 = ((if (l.v22 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v212 as i64) != 0_i64) { 905 } else { 907 });
        }
        905 => {
            return Some(908);
        }
        906 => {
            return Some(907);
        }
        907 => {
            let _ = (((l.v320 as i64).wrapping_add(1_i64)), 64_i64);
            l.v212 = ((if ((l.v317 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v317 = ((l.v317 as i64).wrapping_sub(56_i64) as u64);
            return Some(if (!((l.v212 as i64) != 0_i64)) { 904 } else { 908 });
        }
        908 => {
            return Some(910);
        }
        909 => {
            l.v321 = 0_i64;
            l.v319 = l.v26;
            return Some(910);
        }
        910 => {
            return Some(if (l.v319 != (l.v320 as i64)) { 911 } else { 914 });
        }
        911 => {
            let _ = (((l.v320 as i64).wrapping_add(1_i64)), ((l.v19.wrapping_add(65016_i64)).wrapping_add(8_i64)));
            return Some(912);
        }
        912 => {
            l.v402 = (l.v319.wrapping_add(48_i64));
            l.v326 = (l.v319 as i128);
            l.v327 = ((l.v319.wrapping_add(16_i64)) as i128);
            l.v401 = ((l.v319.wrapping_add(32_i64)) as i128);
            l.v400 = ((l.v327 as i64) as i128);
            l.v399 = ((l.v326 as i64) as i128);
            l.v319 = (l.v319 as i64).wrapping_add(56_i64);
            let _ = ((((l.v320 as i64).wrapping_add(1_i64)).wrapping_sub(8_i64)), (l.v25 as i64));
            l.v328 = ((l.v400 as i64) as i128);
            l.v329 = ((l.v401 as i64) as i128);
            let _ = (((l.v320 as i64).wrapping_add(1_i64)), (l.v399 as i64));
            let _ = ((((l.v320 as i64).wrapping_add(1_i64)).wrapping_add(16_i64)), (l.v328 as i64));
            let _ = ((((l.v320 as i64).wrapping_add(1_i64)).wrapping_add(32_i64)), (l.v329 as i64));
            l.v22 = l.v402;
            let _ = ((((l.v320 as i64).wrapping_add(1_i64)).wrapping_add(48_i64)), l.v402);
            l.v321 = (l.v321 as i64).wrapping_add(1_i64) as i64;
            let _ = (((l.v320 as i64).wrapping_add(1_i64)), 64_i64);
            return Some(if (l.v319 != (l.v320 as i64)) { 912 } else { 913 });
        }
        913 => {
            return Some(914);
        }
        914 => {
            return Some(if ((l.v27 as i64) == ((0.0_f64).to_bits() as i64)) { 915 } else { 917 });
        }
        915 => {
            let _ = ((l.v19.wrapping_add(65032_i64)), (l.v29.wrapping_add(l.v321)));
            l.v18 = l.v369;
            l.v20 = l.v376;
            return Some(921);
        }
        916 => {
            return Some(917);
        }
        917 => {
            return Some(918);
        }
        918 => {
            let _ = free(&[l.v26]);
            return Some(919);
        }
        919 => {
            let _ = ((l.v19.wrapping_add(65032_i64)), (l.v29.wrapping_add(l.v321)));
            l.v212 = ((if ((l.v28 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v18 = l.v369;
            l.v20 = l.v376;
            return Some(if (!((l.v212 as i64) != 0_i64)) { 920 } else { 922 });
        }
        _ => None,
    }
}

// split-helper 24/24 | addr=0x7f3ae0 | source=crates/kr-app/src/play/mod.rs:617 | blocks=920..929
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7f3ae0_part23(l: &mut Locals7F3AE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6e6820 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_75ed70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_82b710 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_871f00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        920 => {
            return Some(921);
        }
        921 => {
            let _ = sub_82b710(&[l.v19, l.v22, ((l.v320 as i64).wrapping_add(1_i64)), l.v319, (l.v317 as i64), 0_i64]);
            return Some(922);
        }
        922 => {
            return Some(923);
        }
        923 => {
            return Some(if (((if (l.src != 2_i64) { 1_i64 } else { 0_i64 }) & (l.v345 as i64)) != 0_i64) { 924 } else { 925 });
        }
        924 => {
            let _ = sub_6e6820(&[l.src]);
            return Some(925);
        }
        925 => {
            return Some(if (_InterlockedDecrement64(&[l.v20]) == 0_i64) { 926 } else { 927 });
        }
        926 => {
            let _ = sub_75ed70(&[l.v20]);
            return Some(927);
        }
        927 => {
            l._ret = sub_871f00(&[l.v18]);
            return None;
        }
        928 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x7f3ae0 | size=15996B | source=crates/kr-app/src/play/mod.rs:617
// attributed_module=kr_app::play | attr_crate=kr-app | attr_source=crates/kr-app/src/play/mod.rs:617 | confidence=low (uncertain)
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_7f3ae0(mut a1: i64, mut a2: i64, mut a3: f64) -> i64 {
    let mut l = Locals7F3AE0 {
        a1,
        a2,
        a3,
        dest: 0_i64,
        i: 0_i64,
        ptr: 0_i64,
        s: 0_i64,
        si128: 0_i128,
        size: 0_u64,
        src: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_u8,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0.0_f64,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_i64,
        v137: 0_i64,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_i64,
        v142: 0_i64,
        v143: 0_i64,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_i64,
        v151: 0.0_f64,
        v152: 0_i64,
        v153: 0_i64,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_u64,
        v157: 0_i64,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_i64,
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
        v174: 0_i64,
        v175: 0_i64,
        v176: 0_i64,
        v177: 0_i64,
        v178: 0_i64,
        v179: 0_i64,
        v18: 0_i64,
        v180: 0_i8,
        v181: 0.0_f64,
        v182: 0.0_f64,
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
        v194: 0_i64,
        v195: 0_i64,
        v196: 0_u64,
        v197: 0_i128,
        v198: 0.0_f64,
        v199: 0_i64,
        v20: 0_i64,
        v200: 0_i64,
        v201: 0_i64,
        v202: 0_i64,
        v203: 0_i64,
        v204: 0_i64,
        v205: 0_u64,
        v206: 0_i8,
        v207: 0_i64,
        v208: 0_i64,
        v209: 0.0_f64,
        v21: 0_i64,
        v210: 0_i64,
        v211: 0.0_f64,
        v212: false,
        v213: 0_i128,
        v214: 0_i128,
        v215: 0_i64,
        v216: 0_i128,
        v217: 0_i128,
        v218: 0_i128,
        v219: 0_i128,
        v22: 0_i64,
        v220: 0_i128,
        v221: 0_i64,
        v222: 0_i128,
        v223: 0.0_f64,
        v224: 0_i64,
        v225: 0_i128,
        v226: 0_u64,
        v227: 0.0_f64,
        v228: 0_u64,
        v229: 0_i32,
        v23: 0_i64,
        v230: 0_i128,
        v231: 0_u64,
        v232: 0_u64,
        v233: 0_i128,
        v234: 0_i64,
        v235: false,
        v236: 0_i64,
        v237: 0_i64,
        v238: false,
        v239: 0_u64,
        v24: 0_i64,
        v240: 0_i64,
        v241: 0_i64,
        v242: 0_i64,
        v243: 0_u64,
        v244: 0_i64,
        v245: 0_i64,
        v246: 0_u64,
        v247: 0_u64,
        v248: 0_i64,
        v249: 0_i32,
        v25: 0.0_f64,
        v250: 0_i8,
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
        v260: 0_u64,
        v261: 0_u64,
        v262: 0_i64,
        v263: 0_i32,
        v264: 0_i8,
        v265: 0_i64,
        v266: 0_i64,
        v267: 0_i64,
        v268: 0_i64,
        v269: 0_i64,
        v27: 0.0_f64,
        v270: 0_i64,
        v271: 0_i64,
        v272: 0_i64,
        v273: 0_i128,
        v274: 0_i128,
        v275: 0_i64,
        v276: 0.0_f64,
        v277: 0_i64,
        v278: 0_i64,
        v279: 0.0_f64,
        v28: 0_u64,
        v280: 0_i8,
        v281: 0_i64,
        v282: 0_i64,
        v283: 0_i64,
        v284: 0_i64,
        v285: 0_i64,
        v286: 0_u64,
        v287: 0_u64,
        v288: 0_i64,
        v289: 0_i32,
        v29: 0_i64,
        v290: 0_i8,
        v291: 0_i64,
        v292: 0_i128,
        v293: 0_i128,
        v294: 0_i64,
        v295: 0_i64,
        v296: 0_u64,
        v297: false,
        v298: 0_i128,
        v299: 0_i64,
        v3: 0_i64,
        v30: 0_u64,
        v300: 0_i64,
        v301: 0_i64,
        v302: 0_i128,
        v303: 0_i128,
        v304: 0_i64,
        v305: 0_i64,
        v306: 0_i64,
        v307: 0_i64,
        v308: 0_i8,
        v309: 0_i64,
        v31: 0_u64,
        v310: 0_i64,
        v311: 0_i64,
        v312: 0_i8,
        v313: 0_u64,
        v314: 0_i64,
        v315: 0.0_f64,
        v316: 0_u64,
        v317: 0_u64,
        v318: 0_u64,
        v319: 0_i64,
        v32: 0_u64,
        v320: 0_u128,
        v321: 0_i64,
        v322: 0_i128,
        v323: 0_i128,
        v324: 0_i128,
        v325: 0_i128,
        v326: 0_i128,
        v327: 0_i128,
        v328: 0_i128,
        v329: 0_i128,
        v33: 0_u64,
        v330: 0_i128,
        v331: 0_i128,
        v332: 0_i128,
        v333: 0_i128,
        v334: 0_i128,
        v335: 0_i128,
        v336: 0_i128,
        v337: 0_i128,
        v338: 0_i128,
        v339: 0_i128,
        v34: 0_u64,
        v340: 0_i64,
        v341: 0_i128,
        v342: 0_i128,
        v344: 0.0_f64,
        v345: 0_i8,
        v346: false,
        v347: 0_i64,
        v348: 0_u64,
        v349: 0_i64,
        v35: 0_u64,
        v350: 0_i64,
        v351: 0_i64,
        v352: 0_i64,
        v353: 0_i64,
        v354: 0_i64,
        v355: 0_i64,
        v356: 0_i64,
        v357: 0_i64,
        v358: 0_i64,
        v359: 0_i64,
        v36: 0_i64,
        v360: 0.0_f64,
        v361: 0_i64,
        v362: 0_i64,
        v363: 0_i64,
        v365: 0.0_f64,
        v366: 0_i128,
        v367: 0_i64,
        v368: 0_i64,
        v369: 0_i64,
        v37: 0_u64,
        v370: 0_i64,
        v371: 0.0_f64,
        v372: 0_u64,
        v373: 0_i64,
        v374: 0_i64,
        v375: 0_i64,
        v376: 0_i64,
        v378: 0_i128,
        v379: 0_i128,
        v38: 0_u64,
        v380: 0_i128,
        v381: 0_i128,
        v382: 0_i64,
        v383: 0_i128,
        v384: 0_i64,
        v385: 0_i64,
        v387: 0_i128,
        v388: 0_i64,
        v39: 0_i64,
        v390: 0_i128,
        v391: 0_i128,
        v392: 0_i128,
        v393: 0_i128,
        v394: 0_i64,
        v395: 0_i8,
        v396: 0_i32,
        v397: 0_i8,
        v398: 0_i32,
        v399: 0_i128,
        v4: 0_i64,
        v40: 0_u32,
        v400: 0_i128,
        v401: 0_i128,
        v402: 0_i64,
        v403: 0_i64,
        v404: 0_i64,
        v405: 0_i64,
        v406: 0_i64,
        v407: 0_i64,
        v408: 0_i8,
        v409: 0_i64,
        v41: 0_i8,
        v411: 0_i64,
        v412: 0_i64,
        v413: 0_u64,
        v414: 0_i64,
        v415: 0_i64,
        v416: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_u64,
        v46: 0_u64,
        v47: 0_u64,
        v48: 0_u64,
        v49: 0_u128,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_u64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v58: 0_u64,
        v59: 0_u64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v65: 0_i64,
        v66: 0_u64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_u64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i32,
        v78: 0_i8,
        v79: 0_i64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_u32,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_u64,
        v9: 0_i64,
        v90: 0_i8,
        v91: 0_u64,
        v92: 0_i128,
        v93: 0.0_f64,
        v94: 0_u64,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0_i8,
        v99: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_7f3ae0_part0(&mut l, _pc),
            1 => sub_7f3ae0_part1(&mut l, _pc),
            2 => sub_7f3ae0_part2(&mut l, _pc),
            3 => sub_7f3ae0_part3(&mut l, _pc),
            4 => sub_7f3ae0_part4(&mut l, _pc),
            5 => sub_7f3ae0_part5(&mut l, _pc),
            6 => sub_7f3ae0_part6(&mut l, _pc),
            7 => sub_7f3ae0_part7(&mut l, _pc),
            8 => sub_7f3ae0_part8(&mut l, _pc),
            9 => sub_7f3ae0_part9(&mut l, _pc),
            10 => sub_7f3ae0_part10(&mut l, _pc),
            11 => sub_7f3ae0_part11(&mut l, _pc),
            12 => sub_7f3ae0_part12(&mut l, _pc),
            13 => sub_7f3ae0_part13(&mut l, _pc),
            14 => sub_7f3ae0_part14(&mut l, _pc),
            15 => sub_7f3ae0_part15(&mut l, _pc),
            16 => sub_7f3ae0_part16(&mut l, _pc),
            17 => sub_7f3ae0_part17(&mut l, _pc),
            18 => sub_7f3ae0_part18(&mut l, _pc),
            19 => sub_7f3ae0_part19(&mut l, _pc),
            20 => sub_7f3ae0_part20(&mut l, _pc),
            21 => sub_7f3ae0_part21(&mut l, _pc),
            22 => sub_7f3ae0_part22(&mut l, _pc),
            23 => sub_7f3ae0_part23(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x2cbac0 | source=crates/kr-app/src/play/mod.rs:2118 | blocks=199 | chunks=5
#[allow(dead_code)]
struct Locals2CBAC0 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i64,
    a6: i64,
    src: i64,
    v10: i64,
    v12: i64,
    v13: i64,
    v14: u64,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v20: i64,
    v21: u64,
    v22: u64,
    v23: i64,
    v24: i32,
    v25: i8,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: i32,
    v34: i64,
    v35: i64,
    v36: u64,
    v37: i64,
    v38: u64,
    v39: i64,
    v40: i64,
    v41: u8,
    v42: f64,
    v43: u64,
    v44: u64,
    v45: u8,
    v46: i64,
    v47: i64,
    v48: u64,
    v49: i64,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i32,
    v54: i32,
    v55: i32,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: u64,
    v60: f64,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: u64,
    v66: i64,
    v67: i64,
    v68: u64,
    v69: i64,
    v7: i64,
    v71: i128,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: i128,
    v8: i64,
    v80: i8,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: i8,
    v86: i64,
    v87: i16,
    v88: i8,
    v9: i64,
}

// split-helper 1/5 | addr=0x2cbac0 | source=crates/kr-app/src/play/mod.rs:2118 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2cbac0_part0(l: &mut Locals2CBAC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1841720 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f3650 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_631200 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_735c70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_735e80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            // __m256i ptr;
            // __m256i dest;
            return Some(if ((0_i64.wrapping_add(l.a1)) == 1_i64) { 1 } else { 20 });
        }
        1 => {
            let _ = sub_735c70(&[(0_i64.wrapping_add(l.a1)), l.a2, l.a3, l.a4, l.a5, l.a6]);
            l.v7 = (0_i64.wrapping_add(l.a1));
            return Some(if (l.v7 != 0_i64) { 2 } else { 19 });
        }
        2 => {
            let _ = sub_735e80(&[0_i64, (0_i64.wrapping_add(l.a1)), ((0.0_f64).to_bits() as i64), ((l.a1.wrapping_add(88256_i64)).wrapping_add(((l.v7.wrapping_shl((6_i64 as u32))).wrapping_sub(40_i64))))]);
            l.v8 = (l.a1.wrapping_add(88256_i64));
            l.v9 = (0_i64.wrapping_add(l.a1));
            let _ = ((0_i64.wrapping_add(l.a1)), 0_i64);
            return Some(if (l.v9 != 0_i64) { 3 } else { 8 });
        }
        3 => {
            l.v10 = (l.v8.wrapping_add(8_i64));
            return Some(4);
        }
        4 => {
            return Some(if ((l.v10.wrapping_sub(1_i64)) != 0_i64) { 5 } else { 6 });
        }
        5 => {
            return Some(6);
        }
        6 => {
            l.v10 = (l.v10 as i64).wrapping_add(8_i64);
            l.v9 = (l.v9 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v9 != 0_i64) { 4 } else { 7 });
        }
        7 => {
            return Some(8);
        }
        8 => {
            let _ = ((0_i64.wrapping_add(l.a1)), 0_i64);
            l.v78 = ((0_i64.wrapping_add(1_i64)) as i128);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 9 } else { 18 });
        }
        9 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v78 as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = sub_1841720(&[0_i64, 0_i64]);
            return Some(if (0_i64 >= 3_i64) { 10 } else { 15 });
        }
        10 => {
            let _ = ((l.v69.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v69.wrapping_add(1_i64)), 0_i64);
            l.v72 = 3_i64;
            l.v73 = 0_i64;
            l.v74 = 14_i64;
            l.v76 = 0_i64;
            l.v77 = l.v69;
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 14_i64);
            let _ = ((l.v71 as i64), 33615744_i64);
            let _ = (((l.v71 as i64).wrapping_add(1_i64)), 27_i64);
            l.v75 = 730144440321_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 11 } else { 12 });
        }
        11 => {
            let _ = (0_i64, 0_i64);
            return Some(12);
        }
        12 => {
            l.v12 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 13 } else { 14 });
        }
        13 => {
            l.v12 = 0_i64;
            return Some(14);
        }
        14 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v12, 0_i64]); 0_i64 });
            return Some(15);
        }
        15 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 16 } else { 17 });
        }
        16 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(17);
        }
        17 => {
            return Some(18);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v13 = (0_i64.wrapping_add(l.a1));
            l.v14 = ((l.a1.wrapping_add(85656_i64)) as u64);
            return Some(if ((l.a1.wrapping_add(57440_i64)) == 2_i64) { 21 } else { 23 });
        }
        21 => {
            return Some(40);
        }
        22 => {
            return Some(23);
        }
        23 => {
            let _ = sub_631200(&[0_i64, (l.a1.wrapping_add(57440_i64)), 0_i64, 67_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 24 } else { 26 });
        }
        24 => {
            return Some(40);
        }
        25 => {
            return Some(26);
        }
        26 => {
            l.v15 = (0_i64.wrapping_add(1_i64));
            l.v64 = ((0_i64.wrapping_add(0_i64)) as u64);
            let _ = (0_i64, (0_i64.wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            l.v71 = (0_i64 as i128);
            l.v68 = ((0_i64.wrapping_add(1_i64)) as u64);
            let _ = sub_5f3650(&[0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 27 } else { 49 });
        }
        27 => {
            l.v26 = (0_i64.wrapping_add(1_i64));
            return Some(if ((0_i64.wrapping_add(1_i64)) == 1_i64) { 28 } else { 32 });
        }
        28 => {
            l.v32 = (((0_i64.wrapping_add(1_i64)).wrapping_add(8_i64)) & 3_i64);
            return Some(if (((l.v32.wrapping_sub(2_i64)) >= 2_i64) && (l.v32 != 0_i64)) { 29 } else { 31 });
        }
        29 => {
            l.v27 = l.v13;
            l.v28 = (0_i64.wrapping_add(1_i64));
            let _ = (((0_i64.wrapping_add(1_i64)).wrapping_add(8_i64)).wrapping_sub(1_i64));
            return Some(34);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(36);
        }
        32 => {
            return Some(if (((0_i64.wrapping_add(1_i64)) == 0_i64) && (((0_i64.wrapping_add(1_i64)).wrapping_add(16_i64)) != 0_i64)) { 33 } else { 35 });
        }
        33 => {
            l.v27 = l.v13;
            l.v28 = (0_i64.wrapping_add(1_i64));
            let _ = free(&[((0_i64.wrapping_add(1_i64)).wrapping_add(8_i64))]);
            return Some(34);
        }
        34 => {
            l.v26 = l.v28;
            l.v13 = l.v27;
            return Some(35);
        }
        35 => {
            return Some(36);
        }
        36 => {
            let _ = free(&[l.v26]);
            return Some(if ((l.v64 as i64) != 0_i64) { 37 } else { 39 });
        }
        37 => {
            return Some(38);
        }
        38 => {
            let _ = free(&[l.v15]);
            return Some(39);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/5 | addr=0x2cbac0 | source=crates/kr-app/src/play/mod.rs:2118 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2cbac0_part1(l: &mut Locals2CBAC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(if ((l.v14 as i64) == 0_i64) { 41 } else { 43 });
        }
        41 => {
            return Some(162);
        }
        42 => {
            return Some(43);
        }
        43 => {
            return Some(44);
        }
        44 => {
            l.v30 = malloc(&[(l.v14 as i64)]);
            return Some(if (l.v30 != 0_i64) { 45 } else { 47 });
        }
        45 => {
            l.v31 = l.v30;
            let _ = memcpy(&[l.v30, l.v13, (l.v14 as i64)]);
            return Some(163);
        }
        46 => {
            return Some(47);
        }
        47 => {
            let _ = sub_16c973(&[1_i64, (l.v14 as i64)]);
            return Some(198);
        }
        48 => {
            return Some(49);
        }
        49 => {
            l.v61 = l.v15;
            l.v59 = ((l.v14 as i64) as u64);
            let _ = (0_i64, 0_i64);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 5_i64) { 50 } else { 52 });
        }
        50 => {
            return Some(74);
        }
        51 => {
            return Some(52);
        }
        52 => {
            l.v16 = (0_i64.wrapping_add(1_i64));
            return Some(if ((0_i64.wrapping_add(1_i64)) == 0_i64) { 53 } else { 55 });
        }
        53 => {
            return Some(74);
        }
        54 => {
            return Some(55);
        }
        55 => {
            l.v62 = l.v13;
            l.v66 = (0_i64.wrapping_add(2_i64));
            return Some(56);
        }
        56 => {
            l.v17 = (l.v16.wrapping_add(360_i64));
            l.v63 = l.v16;
            l.v67 = (l.v16.wrapping_add(626_i64));
            l.v18 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v67))));
            l.v19 = -1_i64;
            return Some(57);
        }
        57 => {
            return Some(if (l.v18 == 0_i64) { 58 } else { 64 });
        }
        58 => {
            l.v19 = l.v67;
            l.v13 = l.v62;
            return Some(59);
        }
        59 => {
            return Some(if (l.v66 == 0_i64) { 60 } else { 62 });
        }
        60 => {
            return Some(74);
        }
        61 => {
            return Some(62);
        }
        62 => {
            l.v66 = (l.v66 as i64).wrapping_sub(1_i64) as i64;
            l.v16 = (l.v63.wrapping_add(((8_i64.wrapping_mul(l.v19)).wrapping_add(632_i64))));
            return Some(56);
        }
        63 => {
            return Some(64);
        }
        64 => {
            l.v20 = (l.v17.wrapping_add(24_i64));
            l.v21 = ((l.v17.wrapping_add(16_i64)) as u64);
            l.v22 = (((l.v21 as i64).wrapping_sub(6_i64)) as u64);
            return Some(if ((l.v21 as i64) >= 6_i64) { 65 } else { 66 });
        }
        65 => {
            l.v21 = (6_i64 as u64);
            return Some(66);
        }
        66 => {
            l.v23 = ((l.v22 as i64).wrapping_neg());
            l.v24 = (memcmp(&[0_i64, (l.v17.wrapping_add(8_i64)), (l.v21 as i64)]) as i32);
            return Some(if ((l.v24 as i64) != 0_i64) { 67 } else { 68 });
        }
        67 => {
            l.v23 = (l.v24 as i64);
            return Some(68);
        }
        68 => {
            l.v25 = (((if (l.v23 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v23 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v19 = (l.v19 as i64).wrapping_add(1_i64) as i64;
            l.v18 = (l.v18 as i64).wrapping_sub(24_i64);
            l.v17 = l.v20;
            return Some(if ((l.v25 as i64) == 1_i64) { 57 } else { 69 });
        }
        69 => {
            l.v13 = l.v62;
            return Some(if ((l.v25 as i64) != 0_i64) { 70 } else { 72 });
        }
        70 => {
            return Some(59);
        }
        71 => {
            return Some(72);
        }
        72 => {
            l.v29 = (32_i64.wrapping_mul(l.v19));
            return Some(if (((l.v63.wrapping_add(l.v29)) != 2_i64) || ((l.v29.wrapping_add((l.v63.wrapping_add(8_i64)))) != 0_i64)) { 73 } else { 79 });
        }
        73 => {
            return Some(74);
        }
        74 => {
            let _ = sub_5946b0(&[0_i64]);
            l.v15 = l.v61;
            return Some(if ((l.v64 as i64) == 0_i64) { 75 } else { 77 });
        }
        75 => {
            return Some(40);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(38);
        }
        78 => {
            return Some(79);
        }
        79 => {
            l.v33 = ((l.v29.wrapping_add((l.v63.wrapping_add(16_i64)))) as i32);
            let _ = sub_5946b0(&[0_i64]);
            l.v35 = (l.a1.wrapping_add(67256_i64));
            return Some(if ((l.v35.wrapping_add(2_i64)) != 0_i64) { 80 } else { 81 });
        }
        _ => None,
    }
}

// split-helper 3/5 | addr=0x2cbac0 | source=crates/kr-app/src/play/mod.rs:2118 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2cbac0_part2(l: &mut Locals2CBAC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(81);
        }
        81 => {
            let _ = ((l.v35.wrapping_add(2_i64)), -1_i64);
            l.v36 = ((l.v35.wrapping_add(5_i64)) as u64);
            return Some(if ((l.v36 as i64) == 0_i64) { 82 } else { 84 });
        }
        82 => {
            l.v40 = 0_i64;
            l.v14 = ((l.v59 as i64) as u64);
            l.v38 = (l.v61 as u64);
            return Some(140);
        }
        83 => {
            return Some(84);
        }
        84 => {
            l.v37 = (l.v35.wrapping_add(4_i64));
            l.v34 = ((l.v35.wrapping_add(5_i64)) & 3_i64);
            l.v38 = (l.v61 as u64);
            return Some(if ((l.v36 as i64) < 4_i64) { 85 } else { 94 });
        }
        85 => {
            l.v39 = 0_i64;
            return Some(86);
        }
        86 => {
            l.v40 = 0_i64;
            return Some(87);
        }
        87 => {
            return Some(if ((l.v37.wrapping_add((4_i64.wrapping_mul(l.v39)))) != (l.v33 as i64)) { 88 } else { 92 });
        }
        88 => {
            l.v39 = (l.v39 as i64).wrapping_add(1_i64) as i64;
            return Some(if (((l.v34.wrapping_neg()).wrapping_neg()) == 0_i64) { 89 } else { 91 });
        }
        89 => {
            return Some(139);
        }
        90 => {
            return Some(91);
        }
        91 => {
            return Some(87);
        }
        92 => {
            return Some(100);
        }
        93 => {
            return Some(94);
        }
        94 => {
            l.v39 = 0_i64;
            return Some(95);
        }
        95 => {
            return Some(if ((l.v37.wrapping_add((4_i64.wrapping_mul(l.v39)))) == (l.v33 as i64)) { 96 } else { 98 });
        }
        96 => {
            return Some(100);
        }
        97 => {
            return Some(98);
        }
        98 => {
            return Some(if ((l.v37.wrapping_add(((4_i64.wrapping_mul(l.v39)).wrapping_add(4_i64)))) == (l.v33 as i64)) { 99 } else { 128 });
        }
        99 => {
            l.v39 = (l.v39 as i64).wrapping_add(1_i64) as i64;
            return Some(100);
        }
        100 => {
            l.v52 = (l.v39.wrapping_add(1_i64));
            return Some(if ((l.v39.wrapping_add(1_i64)) >= (l.v36 as i64)) { 101 } else { 103 });
        }
        101 => {
            l.v40 = 0_i64;
            return Some(110);
        }
        102 => {
            return Some(103);
        }
        103 => {
            l.v34 = l.v39;
            return Some(if (((l.v39.wrapping_sub((l.v36 as i64))) & 1_i64) == 0_i64) { 104 } else { 107 });
        }
        104 => {
            l.v53 = ((l.v37.wrapping_add(((4_i64.wrapping_mul(l.v39)).wrapping_add(4_i64)))) as i32);
            l.v34 = l.v39;
            return Some(if ((l.v53 as i64) != (l.v33 as i64)) { 105 } else { 106 });
        }
        105 => {
            let _ = ((l.v37.wrapping_add((4_i64.wrapping_mul(l.v39)))), (l.v53 as i64));
            l.v34 = (l.v39.wrapping_add(1_i64));
            return Some(106);
        }
        106 => {
            l.v52 = (l.v39.wrapping_add(2_i64));
            return Some(107);
        }
        107 => {
            return Some(if (((l.v36 as i64).wrapping_sub(2_i64)) == l.v39) { 108 } else { 112 });
        }
        108 => {
            return Some(109);
        }
        109 => {
            l.v40 = ((l.v35.wrapping_add(2_i64)).wrapping_add(1_i64));
            l.v39 = l.v34;
            return Some(110);
        }
        110 => {
            let _ = ((l.v35.wrapping_add(5_i64)), l.v39);
            return Some(139);
        }
        111 => {
            return Some(112);
        }
        112 => {
            return Some(113);
        }
        113 => {
            return Some(if true { 114 } else { 127 });
        }
        114 => {
            l.v54 = ((l.v37.wrapping_add((4_i64.wrapping_mul(l.v52)))) as i32);
            return Some(if ((l.v54 as i64) == (l.v33 as i64)) { 115 } else { 119 });
        }
        115 => {
            l.v55 = ((l.v37.wrapping_add(((4_i64.wrapping_mul(l.v52)).wrapping_add(4_i64)))) as i32);
            return Some(if ((l.v55 as i64) != (l.v33 as i64)) { 116 } else { 118 });
        }
        116 => {
            return Some(121);
        }
        117 => {
            return Some(118);
        }
        118 => {
            return Some(123);
        }
        119 => {
            let _ = ((l.v37.wrapping_add((4_i64.wrapping_mul(0_i64)))), (l.v54 as i64));
            l.v55 = ((l.v37.wrapping_add(((4_i64.wrapping_mul(l.v52)).wrapping_add(4_i64)))) as i32);
            return Some(if ((l.v55 as i64) != (l.v33 as i64)) { 120 } else { 122 });
        }
        _ => None,
    }
}

// split-helper 4/5 | addr=0x2cbac0 | source=crates/kr-app/src/play/mod.rs:2118 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2cbac0_part3(l: &mut Locals2CBAC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            let _ = ((l.v37.wrapping_add((4_i64.wrapping_mul(0_i64)))), (l.v55 as i64));
            return Some(122);
        }
        122 => {
            return Some(123);
        }
        123 => {
            l.v52 = (l.v52 as i64).wrapping_add(2_i64);
            return Some(if ((l.v36 as i64) == l.v52) { 124 } else { 126 });
        }
        124 => {
            return Some(109);
        }
        125 => {
            return Some(126);
        }
        126 => {
            return Some(113);
        }
        127 => {
            return Some(128);
        }
        128 => {
            return Some(if ((l.v37.wrapping_add(((4_i64.wrapping_mul(l.v39)).wrapping_add(8_i64)))) == (l.v33 as i64)) { 129 } else { 131 });
        }
        129 => {
            l.v39 = (l.v39 as i64).wrapping_add(2_i64);
            return Some(100);
        }
        130 => {
            return Some(131);
        }
        131 => {
            return Some(if ((l.v37.wrapping_add(((4_i64.wrapping_mul(l.v39)).wrapping_add(12_i64)))) == (l.v33 as i64)) { 132 } else { 134 });
        }
        132 => {
            l.v39 = (l.v39 as i64).wrapping_add(3_i64);
            return Some(100);
        }
        133 => {
            return Some(134);
        }
        134 => {
            l.v39 = (l.v39 as i64).wrapping_add(4_i64);
            return Some(if (((l.v36 as i64) & 2305843009213693948_i64) != l.v39) { 95 } else { 135 });
        }
        135 => {
            return Some(if (((l.v36 as i64) & 3_i64) != 0_i64) { 136 } else { 138 });
        }
        136 => {
            return Some(86);
        }
        137 => {
            return Some(138);
        }
        138 => {
            l.v40 = 0_i64;
            return Some(139);
        }
        139 => {
            l.v14 = ((l.v59 as i64) as u64);
            return Some(140);
        }
        140 => {
            let _ = ((l.v35.wrapping_add(2_i64)), l.v40);
            l.v41 = (__readfsbyte(&[4294962568_i64]) as u8);
            return Some(if ((l.v41 as i64) == 0_i64) { 141 } else { 146 });
        }
        141 => {
            l.v42 = (sub_b68380(&[l.v34]) as f64);
            return Some(if (__readfsqword(&[4294962528_i64]) == 0_i64) { 142 } else { 144 });
        }
        142 => {
            return Some(155);
        }
        143 => {
            return Some(144);
        }
        144 => {
            return Some(145);
        }
        145 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(146);
        }
        146 => {
            return Some(if ((l.v41 as i64) != 1_i64) { 147 } else { 151 });
        }
        147 => {
            return Some(if ((l.v64 as i64) != 0_i64) { 148 } else { 149 });
        }
        148 => {
            let _ = free(&[l.v61]);
            let _ = sub_225610(&[0_i64]);
            return Some(149);
        }
        149 => {
            return Some(187);
        }
        150 => {
            return Some(151);
        }
        151 => {
            let _ = sub_182f040(&[(__readfsqword(&[0_i64]).wrapping_sub(4768_i64)), 0_i64]);
            let _ = __writefsbyte(&[4294962568_i64, 0_i64]);
            l.v14 = ((l.v59 as i64) as u64);
            l.v13 = l.v62;
            l.v38 = (l.v61 as u64);
            l.v42 = (sub_b68380(&[l.v56]) as f64);
            return Some(if (__readfsqword(&[4294962528_i64]) != 0_i64) { 152 } else { 154 });
        }
        152 => {
            return Some(145);
        }
        153 => {
            return Some(154);
        }
        154 => {
            return Some(155);
        }
        155 => {
            let _ = __writefsqword(&[4294962528_i64, -1_i64]);
            return Some(if (__readfsqword(&[4294962536_i64]) <= 0_i64) { 156 } else { 157 });
        }
        156 => {
            l.v43 = (0_i64 as u64);
            return Some(158);
        }
        157 => {
            l.v60 = ((l.v42 as i64) as f64);
            let _ = free(&[__readfsqword(&[4294962544_i64])]);
            l.v42 = ((l.v60 as i64) as f64);
            l.v43 = ((__readfsqword(&[4294962528_i64]).wrapping_add(1_i64)) as u64);
            return Some(158);
        }
        158 => {
            let _ = __writefsqword(&[4294962536_i64, (l.v64 as i64)]);
            let _ = __writefsqword(&[4294962544_i64, (l.v38 as i64)]);
            let _ = __writefsqword(&[4294962552_i64, (l.v68 as i64)]);
            let _ = __writefsqword(&[4294962560_i64, ((l.v42 as i64).wrapping_add(((5000.0_f64).to_bits() as i64)))]);
            let _ = __writefsqword(&[4294962528_i64, (l.v43 as i64)]);
            return Some(if ((l.v14 as i64) != 0_i64) { 159 } else { 161 });
        }
        159 => {
            return Some(44);
        }
        _ => None,
    }
}

// split-helper 5/5 | addr=0x2cbac0 | source=crates/kr-app/src/play/mod.rs:2118 | blocks=160..199
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2cbac0_part4(l: &mut Locals2CBAC0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsdword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2cc500 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5d8d40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_82ce70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b44e90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4a1c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f33e7c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            return Some(162);
        }
        162 => {
            l.v31 = (0_i64.wrapping_add(1_i64));
            return Some(163);
        }
        163 => {
            let _ = sub_82ce70(&[l.a1, l.v31, (l.v14 as i64)]);
            return Some(if ((l.a1.wrapping_add(54304_i64)) == 0_i64) { 164 } else { 184 });
        }
        164 => {
            return Some(165);
        }
        165 => {
            let _ = sub_f33e7c(&[(l.a1.wrapping_add(19888_i64)), 0_i64]);
            let _ = ((l.a1.wrapping_add(84483_i64)), 1_i64);
            l.v49 = (0_i64.wrapping_add(l.a1));
            return Some(if (l.v49 == -1_i64) { 166 } else { 168 });
        }
        166 => {
            return Some(180);
        }
        167 => {
            return Some(168);
        }
        168 => {
            let _ = ((l.a1.wrapping_add(84481_i64)), 1_i64);
            l.v50 = (l.a1.wrapping_add(84072_i64));
            let _ = ((0_i64.wrapping_add(2_i64)), -1_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 1_i64);
            let _ = sub_b44e90(&[0_i64, l.v49, l.v50, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 2_i64) { 169 } else { 179 });
        }
        169 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 170 } else { 174 });
        }
        170 => {
            return Some(if ((0_i64.wrapping_add(2_i64)) <= 0_i64) { 171 } else { 173 });
        }
        171 => {
            return Some(180);
        }
        172 => {
            return Some(173);
        }
        173 => {
            l.v51 = (0_i64.wrapping_add(3_i64));
            return Some(178);
        }
        174 => {
            return Some(if ((0_i64.wrapping_add(1_i64)) == 0_i64) { 175 } else { 177 });
        }
        175 => {
            return Some(180);
        }
        176 => {
            return Some(177);
        }
        177 => {
            l.v51 = (0_i64.wrapping_add(2_i64));
            return Some(178);
        }
        178 => {
            let _ = free(&[l.v51]);
            return Some(179);
        }
        179 => {
            return Some(180);
        }
        180 => {
            return Some(if ((l.v14 as i64) != 0_i64) { 181 } else { 182 });
        }
        181 => {
            let _ = free(&[l.v31]);
            return Some(182);
        }
        182 => {
            return None;
        }
        183 => {
            return Some(184);
        }
        184 => {
            l.v44 = ((__readfsqword(&[0_i64]).wrapping_sub(5064_i64)) as u64);
            l.v45 = (__readfsbyte(&[4294962520_i64]) as u8);
            return Some(if ((l.v45 as i64) != 0_i64) { 185 } else { 189 });
        }
        185 => {
            return Some(if ((l.v45 as i64) == 2_i64) { 186 } else { 188 });
        }
        186 => {
            return Some(187);
        }
        187 => {
            let _ = sub_225610(&[0_i64]);
            return Some(188);
        }
        188 => {
            let _ = sub_182f040(&[(l.v44 as i64), 0_i64]);
            let _ = __writefsbyte(&[4294962520_i64, 0_i64]);
            return Some(189);
        }
        189 => {
            l.v46 = malloc(&[28_i64]);
            return Some(if (l.v46 != 0_i64) { 190 } else { 197 });
        }
        190 => {
            let _ = ((l.v46.wrapping_add(12_i64)), (0_i64.wrapping_add(12_i64)));
            let _ = (l.v46, 0_i64);
            l.v88 = (0_i64 as i8);
            l.v87 = (0_i64 as i16);
            let _ = ((l.src.wrapping_add(0_i64)), 0_i64);
            l.v85 = (-1_i64 as i8);
            let _ = ((l.src.wrapping_add(9_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(10_i64)), 1_i64);
            let _ = ((l.src.wrapping_add(11_i64)), 0_i64);
            let _ = ((l.src.wrapping_add(12_i64)), -1_i64);
            l.v80 = (0_i64 as i8);
            l.v84 = -1_i64;
            l.v81 = 7_i64;
            l.v82 = l.v46;
            l.v83 = 7_i64;
            let _ = ((l.src.wrapping_add(4_i64)), -1_i64);
            let _ = ((l.src.wrapping_add(2_i64)), 0_i64);
            l.v86 = 0_i64;
            let _ = sub_b4a1c0(&[l.src, ((0.0_f64).to_bits() as i64)]);
            let _ = memcpy(&[0_i64, (l.a1.wrapping_add(54032_i64)), 280_i64]);
            let _ = memcpy(&[(l.a1.wrapping_add(54032_i64)), l.src, 280_i64]);
            return Some(if (__readfsqword(&[4294962232_i64]) != 0_i64) { 191 } else { 192 });
        }
        191 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(192);
        }
        192 => {
            let _ = __writefsqword(&[4294962232_i64, -1_i64]);
            l.v47 = ((l.v44 as i64).wrapping_add(8_i64));
            return Some(if (__readfsdword(&[4294962240_i64]) == 2_i64) { 193 } else { 194 });
        }
        193 => {
            l.v48 = (0_i64 as u64);
            return Some(195);
        }
        194 => {
            let _ = sub_5d8d40(&[l.v47]);
            l.v48 = ((__readfsqword(&[4294962232_i64]).wrapping_add(1_i64)) as u64);
            return Some(195);
        }
        195 => {
            let _ = memcpy(&[l.v47, 0_i64, 280_i64]);
            let _ = __writefsqword(&[4294962232_i64, (l.v48 as i64)]);
            return Some(165);
        }
        196 => {
            return Some(197);
        }
        197 => {
            return Some(198);
        }
        198 => {
            let _ = sub_16c973(&[4_i64, 28_i64]);
            let _ = sub_2cc500(&[l.v57, l.v58]);
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x2cbac0 | size=2611B | source=crates/kr-app/src/play/mod.rs:2118
// attributed_module=kr_app::play::ioui | attr_crate=kr-app | attr_source=crates/kr-app/src/play/ioui.rs:920 | confidence=low (uncertain)
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_2cbac0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: i64) {
    let mut l = Locals2CBAC0 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        src: 0_i64,
        v10: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_u64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_u64,
        v22: 0_u64,
        v23: 0_i64,
        v24: 0_i32,
        v25: 0_i8,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i32,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_u64,
        v37: 0_i64,
        v38: 0_u64,
        v39: 0_i64,
        v40: 0_i64,
        v41: 0_u8,
        v42: 0.0_f64,
        v43: 0_u64,
        v44: 0_u64,
        v45: 0_u8,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_u64,
        v49: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i32,
        v54: 0_i32,
        v55: 0_i32,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_u64,
        v60: 0.0_f64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_u64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_u64,
        v69: 0_i64,
        v7: 0_i64,
        v71: 0_i128,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i128,
        v8: 0_i64,
        v80: 0_i8,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i8,
        v86: 0_i64,
        v87: 0_i16,
        v88: 0_i8,
        v9: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_2cbac0_part0(&mut l, _pc),
            1 => sub_2cbac0_part1(&mut l, _pc),
            2 => sub_2cbac0_part2(&mut l, _pc),
            3 => sub_2cbac0_part3(&mut l, _pc),
            4 => sub_2cbac0_part4(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0x7bfb60 | source=crates/kr-app/src/play/mod.rs:2199 | blocks=1190 | chunks=30
#[allow(dead_code)]
struct Locals7BFB60 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i64,
    a6: i64,
    a7: i64,
    dest: i64,
    i: i64,
    j: u64,
    p_ptr: i64,
    p_s2: i64,
    result: i64,
    s1: i64,
    s1a: i64,
    s1b: i64,
    s1c: i64,
    s1d: i32,
    s1e: f64,
    s1f: f64,
    s1g: i64,
    s1h: f64,
    si128: i128,
    size: u64,
    src: i64,
    v10: i64,
    v100: i64,
    v101: i64,
    v102: u64,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: i64,
    v107: i64,
    v108: u64,
    v109: i64,
    v11: i64,
    v110: i64,
    v111: u64,
    v112: u64,
    v113: i64,
    v114: i32,
    v115: i8,
    v116: u64,
    v117: i64,
    v118: i64,
    v119: u64,
    v12: i64,
    v120: u64,
    v121: u64,
    v122: i64,
    v123: i32,
    v124: i8,
    v125: i64,
    v126: i64,
    v127: u64,
    v128: i64,
    v129: i64,
    v13: i64,
    v130: u64,
    v131: i64,
    v132: u64,
    v133: i64,
    v134: i64,
    v135: i64,
    v136: i64,
    v137: i64,
    v138: i64,
    v139: i64,
    v14: bool,
    v140: i64,
    v141: i64,
    v142: u64,
    v143: u64,
    v144: i64,
    v145: i64,
    v146: u64,
    v147: i64,
    v148: u64,
    v149: u64,
    v15: i64,
    v150: i64,
    v151: i64,
    v152: u64,
    v153: u64,
    v154: i64,
    v155: i64,
    v156: i64,
    v157: u64,
    v158: i64,
    v159: u64,
    v16: i64,
    v160: i64,
    v161: u64,
    v162: u64,
    v163: i64,
    v164: u64,
    v165: i64,
    v166: i64,
    v167: u64,
    v168: u64,
    v169: i64,
    v17: f64,
    v170: u64,
    v171: i64,
    v172: i64,
    v173: u64,
    v174: i64,
    v175: i64,
    v176: u64,
    v177: i64,
    v178: i128,
    v179: i64,
    v18: i64,
    v180: u64,
    v181: u64,
    v182: i64,
    v183: i64,
    v184: i64,
    v185: u64,
    v186: u64,
    v187: i64,
    v188: i32,
    v189: u64,
    v19: u64,
    v190: i64,
    v191: i64,
    v192: u64,
    v193: i64,
    v194: i64,
    v195: u64,
    v196: i64,
    v197: i64,
    v198: i64,
    v199: i64,
    v20: i64,
    v200: i64,
    v201: i64,
    v202: i64,
    v203: i64,
    v204: i64,
    v205: u32,
    v206: i32,
    v207: u32,
    v208: i64,
    v209: i64,
    v21: i64,
    v210: i64,
    v211: i64,
    v212: i64,
    v213: i64,
    v214: i64,
    v215: i64,
    v216: i64,
    v217: i64,
    v218: i128,
    v219: i128,
    v22: i64,
    v220: u64,
    v221: i64,
    v222: u32,
    v223: i32,
    v224: u32,
    v225: i32,
    v226: i64,
    v227: f64,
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
    v245: i8,
    v246: i32,
    v247: i64,
    v248: i64,
    v249: i64,
    v25: i64,
    v250: i128,
    v251: i64,
    v252: i64,
    v253: i64,
    v254: u64,
    v255: u64,
    v256: i128,
    v257: i64,
    v258: i64,
    v259: i128,
    v26: i64,
    v260: i64,
    v261: i128,
    v262: i128,
    v263: i128,
    v264: u64,
    v265: u64,
    v266: i64,
    v267: i128,
    v268: u64,
    v269: u64,
    v27: u64,
    v270: i128,
    v271: i128,
    v272: i128,
    v273: i128,
    v274: f64,
    v275: i128,
    v276: i128,
    v277: i128,
    v278: i64,
    v279: i64,
    v28: i64,
    v280: i64,
    v281: i64,
    v282: i64,
    v283: u64,
    v284: i64,
    v285: u64,
    v286: u64,
    v287: i64,
    v288: i32,
    v289: i8,
    v29: i64,
    v290: i64,
    v291: i64,
    v292: i64,
    v293: i64,
    v294: i64,
    v295: i64,
    v296: u64,
    v297: i64,
    v298: f64,
    v299: i128,
    v30: i64,
    v300: i64,
    v301: i64,
    v302: i64,
    v303: u64,
    v304: i64,
    v305: u64,
    v306: u64,
    v307: i64,
    v308: i32,
    v309: i8,
    v31: i64,
    v310: bool,
    v311: i64,
    v312: i64,
    v313: i64,
    v314: i64,
    v315: f64,
    v316: i128,
    v317: i64,
    v318: i64,
    v319: i64,
    v32: i64,
    v320: u64,
    v321: i64,
    v322: u64,
    v323: u64,
    v324: i64,
    v325: i32,
    v326: i8,
    v327: i64,
    v328: i32,
    v329: i64,
    v33: i64,
    v330: f64,
    v331: i64,
    v332: i64,
    v333: i128,
    v334: i64,
    v335: u64,
    v336: f64,
    v337: i128,
    v338: u64,
    v339: i128,
    v34: u64,
    v340: u64,
    v341: i64,
    v342: i64,
    v343: i64,
    v344: i64,
    v345: u64,
    v346: i128,
    v347: i64,
    v348: i64,
    v349: i64,
    v35: bool,
    v350: f64,
    v351: i64,
    v352: i64,
    v353: i64,
    v354: i64,
    v355: i64,
    v356: i64,
    v357: u8,
    v358: u8,
    v359: f64,
    v36: i32,
    v360: f64,
    v361: f64,
    v362: i64,
    v364: i64,
    v365: i64,
    v366: f64,
    v367: i64,
    v368: i64,
    v369: i64,
    v37: i64,
    v370: i64,
    v371: i64,
    v373: i128,
    v374: i128,
    v376: u64,
    v377: i128,
    v379: u64,
    v38: i64,
    v380: i64,
    v381: i64,
    v382: i64,
    v383: i128,
    v384: i64,
    v385: i8,
    v386: u8,
    v387: i64,
    v388: i64,
    v389: i64,
    v39: i64,
    v390: i64,
    v391: i64,
    v392: i128,
    v393: i64,
    v394: f64,
    v395: bool,
    v396: i64,
    v397: i8,
    v398: i32,
    v399: i32,
    v40: i64,
    v400: i8,
    v401: i8,
    v402: i64,
    v403: i64,
    v404: i64,
    v405: i64,
    v406: i64,
    v407: i128,
    v408: f64,
    v409: i64,
    v41: i64,
    v410: i64,
    v411: i64,
    v413: i64,
    v414: i64,
    v415: i64,
    v416: i64,
    v417: i64,
    v418: i64,
    v419: i64,
    v42: f64,
    v420: u64,
    v422: i64,
    v423: i64,
    v424: i64,
    v425: i64,
    v426: i64,
    v427: f64,
    v428: i64,
    v429: i64,
    v43: i64,
    v430: i64,
    v431: i64,
    v44: u32,
    v442: u64,
    v443: i64,
    v445: i64,
    v446: u64,
    v447: u64,
    v448: i64,
    v449: i64,
    v45: u32,
    v450: i64,
    v451: i128,
    v452: i128,
    v453: i128,
    v454: i128,
    v455: i64,
    v456: i64,
    v457: i128,
    v458: i64,
    v459: i128,
    v46: u32,
    v460: i128,
    v461: i64,
    v462: i64,
    v463: i64,
    v464: u64,
    v465: i64,
    v466: i128,
    v467: i64,
    v469: i128,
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
    v487: i128,
    v488: i64,
    v489: u64,
    v49: i64,
    v490: u64,
    v491: i64,
    v492: i64,
    v493: i64,
    v494: i64,
    v495: i64,
    v496: i64,
    v497: i64,
    v498: i64,
    v499: i64,
    v50: i64,
    v500: i64,
    v501: i64,
    v502: u64,
    v503: u64,
    v504: i64,
    v505: i64,
    v506: i64,
    v507: i64,
    v508: i64,
    v509: f64,
    v51: i64,
    v510: i64,
    v511: i32,
    v512: i64,
    v513: i64,
    v514: i64,
    v515: i32,
    v516: i32,
    v517: i128,
    v518: i128,
    v519: i32,
    v52: f64,
    v520: i64,
    v521: i64,
    v522: i64,
    v523: i8,
    v524: i64,
    v525: i64,
    v526: i8,
    v527: i64,
    v528: i64,
    v529: i8,
    v53: i64,
    v530: i64,
    v531: i64,
    v532: i8,
    v533: i64,
    v534: i64,
    v535: i8,
    v536: i64,
    v537: i64,
    v538: i8,
    v539: i64,
    v54: u8,
    v540: i64,
    v541: i8,
    v542: i64,
    v543: i64,
    v544: i8,
    v545: i64,
    v546: i64,
    v547: i8,
    v548: i64,
    v549: i64,
    v55: i64,
    v550: i8,
    v551: i64,
    v552: i64,
    v553: i8,
    v554: i64,
    v555: i64,
    v556: i8,
    v557: i64,
    v558: i64,
    v559: i8,
    v56: f64,
    v560: i64,
    v561: i64,
    v562: i8,
    v563: i64,
    v564: i64,
    v565: i8,
    v566: i128,
    v567: i8,
    v568: i64,
    v569: i64,
    v57: u8,
    v570: i128,
    v571: i64,
    v572: i64,
    v573: i32,
    v574: i64,
    v575: i32,
    v576: i8,
    v577: i32,
    v578: i8,
    v579: i64,
    v58: i64,
    v582: i128,
    v583: i64,
    v586: i64,
    v587: i64,
    v588: i64,
    v589: i64,
    v59: u64,
    v590: i64,
    v591: i64,
    v592: i64,
    v593: i64,
    v594: i64,
    v595: i64,
    v596: i64,
    v597: i64,
    v598: i64,
    v599: i64,
    v60: i128,
    v600: i64,
    v601: i64,
    v602: i64,
    v603: i64,
    v61: i128,
    v63: i64,
    v65: i128,
    v67: i64,
    v68: i32,
    v69: i64,
    v7: i64,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: u64,
    v75: u64,
    v76: i64,
    v77: i64,
    v78: i32,
    v79: u64,
    v8: i64,
    v80: i64,
    v81: i64,
    v82: u64,
    v83: i64,
    v84: i64,
    v85: u64,
    v86: u32,
    v87: u32,
    v88: u32,
    v89: u32,
    v9: i64,
    v90: i64,
    v91: i64,
    v92: u64,
    v94: i128,
    v95: u64,
    v96: i64,
    v97: i64,
    v98: u64,
    v99: u64,
    _ret: i64,
}

// split-helper 1/30 | addr=0x7bfb60 | source=crates/kr-app/src/play/mod.rs:2199 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7bfb60_part0(l: &mut Locals7BFB60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a5e2b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7c8390 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b71920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c3a5b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ca1ad0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cbd700 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            // __m256i s2;
            // __m256i v486;
            // __m256i ptr;
            // __m256i v581;
            l.v496 = 0_i64;
            l.v9 = l.a5;
            l.v449 = l.a4;
            l.v456 = l.a3;
            l.v450 = l.a2;
            l.v10 = l.a1;
            l.v463 = l.a6;
            l.v443 = (l.a1.wrapping_add(57440_i64));
            return Some(if ((l.a1.wrapping_add(57440_i64)) == 2_i64) { 1 } else { 217 });
        }
        1 => {
            return Some(2);
        }
        2 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[(l.v10.wrapping_add(48_i64))]), 0_i64])]) == 65535_i64) { 3 } else { 5 });
        }
        3 => {
            return Some(71);
        }
        4 => {
            return Some(5);
        }
        5 => {
            l.v356 = (l.v10.wrapping_add(48_i64));
            return Some(if (l.v443 == 2_i64) { 6 } else { 7 });
        }
        6 => {
            let _ = ({ let _ = (l.v10.wrapping_add(12080_i64)); ({ let _ = l.v450; ({ let _ = l.v456; ({ let _ = l.a7; (l.v10.wrapping_add(48_i64)) }) }) }) });
            return Some(7);
        }
        7 => {
            l.v357 = ((l.v10.wrapping_add(57428_i64)) as u8);
            let _ = ((l.v10.wrapping_add(6558_i64)), (l.v357 as i64));
            let _ = ((l.v10.wrapping_add(6560_i64)), (if (0_i64 != 0_i64) { 1_i64 } else { 0_i64 }));
            l.v358 = ((l.v10.wrapping_add(54712_i64)) as u8);
            return Some(if (((l.v358 as i64) & (l.v357 as i64)) != 0_i64) { 8 } else { 134 });
        }
        8 => {
            l.s1e = ((l.v10.wrapping_add(54720_i64)) as f64);
            l.v359 = (sub_b68380(&[l.a1]) as f64);
            return Some(if (((l.v10.wrapping_add(6557_i64)) == 1_i64) && ((l.v10.wrapping_add(1926_i64)) == 0_i64)) { 9 } else { 16 });
        }
        9 => {
            l.v380 = (l.v10.wrapping_add(5640_i64));
            return Some(if (l.v380 != 0_i64) { 10 } else { 11 });
        }
        10 => {
            let _ = ((l.v10.wrapping_add(5640_i64)), (l.v380.wrapping_sub(1_i64)));
            l.v381 = (l.v10.wrapping_add(5632_i64));
            l.v382 = (27_i64.wrapping_mul((l.v380.wrapping_sub(1_i64))));
            l.v383 = (_mm_loadu_si128(&[(l.v381.wrapping_add((l.v380.wrapping_add((l.v382.wrapping_sub(1_i64))))))]) as i128);
            let _ = (((0_i64.wrapping_add(1_i64)).wrapping_add(4_i64)), _mm_loadu_si128(&[(l.v381.wrapping_add((l.v380.wrapping_add(((l.v382.wrapping_sub(1_i64)).wrapping_add(12_i64))))))]));
            let _ = (0_i64, (l.v383 as i64));
            let _ = ((l.v10.wrapping_add(1927_i64)), 1_i64);
            let _ = ((l.v10.wrapping_add(1768_i64)), 0_i64);
            let _ = ((l.v10.wrapping_add(1776_i64)), 4_i64);
            let _ = ((l.v442 as i64), (l.v359 as i64));
            let _ = sub_c3a5b0(&[(l.v10.wrapping_add(624_i64)), 0_i64]);
            l.v359 = ((l.v442 as i64) as f64);
            let _ = ((l.v10.wrapping_add(1927_i64)), 0_i64);
            l.v384 = (l.v10.wrapping_add(5640_i64));
            l.v385 = ((l.v10.wrapping_add(6557_i64)) as i8);
            l.v386 = ((l.v10.wrapping_add(1926_i64)) as u8);
            return Some(12);
        }
        11 => {
            l.v385 = (1_i64 as i8);
            l.v386 = (0_i64 as u8);
            l.v384 = 0_i64;
            return Some(12);
        }
        12 => {
            l.v360 = ((l.s1e as i64) as f64);
            return Some(if ((((if (l.v384 == 0_i64) { 1_i64 } else { 0_i64 }) & (((l.v386 as i64) ^ 1_i64) & (l.v385 as i64))) == 0_i64) && (((l.v359 as i64).wrapping_sub((l.s1e as i64))) <= ((3000.0_f64).to_bits() as i64))) { 13 } else { 15 });
        }
        13 => {
            return Some(129);
        }
        14 => {
            return Some(15);
        }
        15 => {
            return Some(20);
        }
        16 => {
            l.v360 = ((l.s1e as i64) as f64);
            return Some(if (((l.v359 as i64).wrapping_sub((l.s1e as i64))) <= ((3000.0_f64).to_bits() as i64)) { 17 } else { 19 });
        }
        17 => {
            return Some(129);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(20);
        }
        20 => {
            let _ = ((l.v10.wrapping_add(54712_i64)), 0_i64);
            let _ = ((l.v10.wrapping_add(57428_i64)), 0_i64);
            return Some(if (0_i64 >= 3_i64) { 21 } else { 128 });
        }
        21 => {
            let _ = (l.dest, ((l.v359 as i64).wrapping_sub((l.v360 as i64))));
            let _ = ((l.v361 as i64), 1_i64);
            return Some(if ((l.v10.wrapping_add(1926_i64)) != 0_i64) { 22 } else { 23 });
        }
        22 => {
            l.v361 = (0_i64 as f64);
            return Some(23);
        }
        23 => {
            l.v362 = 38_i64;
            return Some(if ((l.v10.wrapping_add(1926_i64)) == 0_i64) { 24 } else { 25 });
        }
        24 => {
            l.v362 = 0_i64;
            return Some(25);
        }
        25 => {
            l.v509 = ((l.v361 as i64) as f64);
            let _ = (l.v510, l.v362);
            let _ = ((0_i64.wrapping_add(0_i64)), l.dest);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v509 as i64));
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 3_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = (((l.v582 as i64).wrapping_add(0_i64)), 12_i64);
            l.v583 = 0_i64;
            l.p_s2 = 0_i64;
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 12_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 33671385_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 29_i64);
            let _ = (((l.v582 as i64).wrapping_add(1_i64)), 9307194130433_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 26 } else { 27 });
        }
        26 => {
            let _ = (0_i64, 0_i64);
            return Some(27);
        }
        27 => {
            l.v364 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 28 } else { 29 });
        }
        28 => {
            l.v364 = 0_i64;
            return Some(29);
        }
        29 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v364, 0_i64]); 0_i64 });
            l.v365 = (0_i64.wrapping_add(l.v10));
            return Some(if (l.v365 == -1_i64) { 30 } else { 46 });
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(if ((l.v365 == -1_i64) || ((l.v10.wrapping_add(57429_i64)) == 0_i64)) { 32 } else { 38 });
        }
        32 => {
            let _ = sub_b68e70(&[0_i64, 0_i64, 14_i64]);
            let _ = sub_cbd700(&[l.v356, ((2.0_f64).to_bits() as i64)]);
            let _ = sub_b71920(&[0_i64]);
            return Some(if (l.v443 != 2_i64) { 33 } else { 37 });
        }
        33 => {
            return Some(34);
        }
        34 => {
            l.v509 = ((((((l.v509 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as f64);
            let _ = ((l.v510.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v510.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v510.wrapping_add(24_i64)), _mm_load_si128(&[0_i64]));
            return Some(35);
        }
        35 => {
            l.v511 = (0_i64 as i32);
            l.v512 = l.v9;
            l.v513 = 0_i64;
            let _ = (((l.v487 as i64).wrapping_add(1_i64)), 0_i64);
            l.v488 = 8_i64;
            let _ = ((0_i64.wrapping_add(3_i64)), (l.v509 as i64));
            let _ = (((l.v487 as i64).wrapping_add(0_i64)), 1_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), -1_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 2_i64);
            l.v489 = (0_i64 as u64);
            l.v490 = ((((((l.v490 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as u64);
            let _ = sub_1a5e2b0(&[0_i64, l.v449, 0_i64]);
            let _ = sub_7c8390(&[0_i64]);
            return Some(71);
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(44);
        }
        38 => {
            let _ = sub_b68e70(&[0_i64, 0_i64, 8_i64]);
            let _ = sub_ca1ad0(&[l.v356, l.v449, l.v9, 0_i64]);
            let _ = sub_b71920(&[0_i64]);
            l.v398 = (((l.v10.wrapping_add(6516_i64)).wrapping_add(1_i64)) as i32);
            return Some(if (((l.v10.wrapping_add(792_i64)) | (l.v10.wrapping_add(9824_i64))) != 0_i64) { 39 } else { 40 });
        }
        39 => {
            l.v398 = (0_i64 as i32);
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/30 | addr=0x7bfb60 | source=crates/kr-app/src/play/mod.rs:2199 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7bfb60_part1(l: &mut Locals7BFB60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_119f360 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18dbb8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_600450 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_66c1f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b71920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ca1ad0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            let _ = ((l.v10.wrapping_add(6516_i64)), (l.v398 as i64));
            return Some(if (l.v443 != 2_i64) { 41 } else { 43 });
        }
        41 => {
            return Some(34);
        }
        42 => {
            return Some(43);
        }
        43 => {
            return Some(44);
        }
        44 => {
            let _ = ((l.dest.wrapping_add(7_i64)), 0_i64);
            let _ = ((l.dest.wrapping_add(23_i64)), 0_i64);
            l.v509 = ((((((l.v509 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as f64);
            let _ = ((l.v510.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v510.wrapping_add(1_i64)), l.dest);
            let _ = ((l.v510.wrapping_add(17_i64)), _mm_loadu_si128(&[(l.dest.wrapping_add(16_i64))]));
            let _ = ((l.v510.wrapping_add(32_i64)), 4607182418800017408_i64);
            return Some(35);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(if (((l.v10.wrapping_add(57417_i64)) != 0_i64) || (((l.v10.wrapping_add(54712_i64)) != 0_i64) && ((l.v10.wrapping_add(57428_i64)) == 0_i64))) { 48 } else { 50 });
        }
        48 => {
            return Some(31);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(if ((l.v443 == 2_i64) || (((l.v10.wrapping_add(83550_i64)) == 1_i64) && ((l.v10.wrapping_add(83548_i64)) != 0_i64))) { 51 } else { 53 });
        }
        51 => {
            return Some(126);
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.v399 = ((l.v10.wrapping_add(1896_i64)) as i32);
            return Some(if (((l.v399 as i64) != l.a7) || (((l.v399 as i64) == 76_i64) && (((l.v10.wrapping_add(1900_i64)) != (l.a7.wrapping_add(1_i64))) || ((l.v10.wrapping_add(1904_i64)) != (l.a7.wrapping_add(2_i64)))))) { 54 } else { 56 });
        }
        54 => {
            return Some(126);
        }
        55 => {
            return Some(56);
        }
        56 => {
            return Some(if (0_i64 != 0_i64) { 57 } else { 61 });
        }
        57 => {
            let _ = sub_18dbb8(&[]);
            return Some(if (0_i64 != 1_i64) { 58 } else { 60 });
        }
        58 => {
            return Some(126);
        }
        59 => {
            return Some(60);
        }
        60 => {
            return Some(65);
        }
        61 => {
            return Some(if (0_i64 != 1_i64) { 62 } else { 64 });
        }
        62 => {
            return Some(126);
        }
        63 => {
            return Some(64);
        }
        64 => {
            return Some(65);
        }
        65 => {
            return Some(if ((l.v443 != 2_i64) && (sub_66c1f0(&[l.v443, l.v450, l.v456, l.a7, l.v449]) != 0_i64)) { 66 } else { 125 });
        }
        66 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v443);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v463);
            let _ = sub_b68e70(&[0_i64, 0_i64, 8_i64]);
            l.v400 = (sub_ca1ad0(&[l.v356, l.v449, l.v9, 0_i64]) as i8);
            let _ = sub_b71920(&[0_i64]);
            return Some(if ((l.v400 as i64) != 0_i64) { 67 } else { 70 });
        }
        67 => {
            l.v401 = (0_i64 as i8);
            let _ = (0_i64, 1_i64);
            return Some(if (((l.v401 as i64) == 0_i64) && (0_i64 >= 3_i64)) { 68 } else { 69 });
        }
        68 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 12_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), 12_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = sub_600450(&[0_i64, 95_i64, 3_i64, 0_i64]);
            return Some(69);
        }
        69 => {
            return Some(70);
        }
        70 => {
            return Some(71);
        }
        71 => {
            l.result = (l.v10.wrapping_add(57440_i64));
            return Some(if ((l.v10.wrapping_add(83550_i64)) != 0_i64) { 72 } else { 100 });
        }
        72 => {
            return Some(if (l.result != 2_i64) { 73 } else { 99 });
        }
        73 => {
            return Some(if ((l.v10.wrapping_add(83548_i64)) != 0_i64) { 74 } else { 76 });
        }
        74 => {
            l._ret = l.result;
            return None;
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(77);
        }
        77 => {
            let _ = sub_b68e70(&[(l.v509 as i64), 0_i64, 12_i64]);
            l.v425 = l.v463;
            return Some(if ((0_i64.wrapping_add(l.v10)) == -2_i64) { 78 } else { 82 });
        }
        78 => {
            let _ = sub_b68e70(&[0_i64, 0_i64, 7_i64]);
            let _ = sub_119f360(&[0_i64, l.v450, l.v456, l.a7]);
            let _ = sub_b71920(&[0_i64]);
            let _ = memcpy(&[(0_i64.wrapping_add(l.v10)), 0_i64, 1928_i64]);
            l.v427 = (sub_b68380(&[l.v426]) as f64);
            l.v14 = ((if ((l.v10.wrapping_add(70290_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = ((l.v10.wrapping_add(70290_i64)), 0_i64);
            return Some(if ((l.v14 as i64) != 0_i64) { 79 } else { 81 });
        }
        79 => {
            return Some(84);
        }
        _ => None,
    }
}

// split-helper 3/30 | addr=0x7bfb60 | source=crates/kr-app/src/play/mod.rs:2199 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7bfb60_part2(l: &mut Locals7BFB60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_118e880 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_119dd80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_119f360 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b71920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(94);
        }
        82 => {
            l.v427 = (sub_b68380(&[l.v424]) as f64);
            l.v14 = ((if ((l.v10.wrapping_add(70290_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = ((l.v10.wrapping_add(70290_i64)), 0_i64);
            return Some(if ((l.v14 as i64) != 0_i64) { 83 } else { 93 });
        }
        83 => {
            return Some(84);
        }
        84 => {
            l.s1h = ((l.v427 as i64) as f64);
            let _ = sub_b68e70(&[0_i64, 0_i64, 10_i64]);
            let _ = sub_118e880(&[(0_i64.wrapping_add(l.v10)), l.v450, l.v456, l.v443, l.v449]);
            let _ = sub_b71920(&[0_i64]);
            let _ = ((l.v10.wrapping_add(70184_i64)), ((sub_b68380(&[l.v428]).wrapping_sub((l.s1h as i64))).wrapping_mul(((1000.0_f64).to_bits() as i64))));
            l.v429 = (0_i64.wrapping_add(l.v10));
            return Some(if (l.v429 == 0_i64) { 85 } else { 90 });
        }
        85 => {
            return Some(86);
        }
        86 => {
            l.v14 = ((if ((l.v10.wrapping_add(70291_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = ((l.v10.wrapping_add(70291_i64)), 0_i64);
            return Some(if (((l.v14 as i64) != 0_i64) && (((0_i64.wrapping_add(l.v10)) != 0_i64) && (((l.v10.wrapping_add(67736_i64)).wrapping_add(16_i64)) != 0_i64))) { 87 } else { 88 });
        }
        87 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 1_i64);
            let _ = sub_119dd80(&[(0_i64.wrapping_add(l.v10)), l.v450, l.v449, l.v9, l.v425, 0_i64]);
            return Some(88);
        }
        88 => {
            l._ret = sub_b71920(&[(l.v509 as i64)]);
            return None;
        }
        89 => {
            return Some(90);
        }
        90 => {
            return Some(91);
        }
        91 => {
            let _ = ((l.v429.wrapping_add(232_i64)), 0_i64);
            return Some(86);
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(94);
        }
        94 => {
            l.v429 = (0_i64.wrapping_add(l.v10));
            return Some(if (l.v429 == 0_i64) { 95 } else { 97 });
        }
        95 => {
            return Some(86);
        }
        96 => {
            return Some(97);
        }
        97 => {
            return Some(91);
        }
        98 => {
            return Some(99);
        }
        99 => {
            return Some(104);
        }
        100 => {
            return Some(if (l.result != 2_i64) { 101 } else { 103 });
        }
        101 => {
            return Some(77);
        }
        102 => {
            return Some(103);
        }
        103 => {
            return Some(104);
        }
        104 => {
            return Some(if ((l.v10.wrapping_add(70304_i64)) == 2_i64) { 105 } else { 114 });
        }
        105 => {
            l.v422 = l.v463;
            l.v423 = (l.v10.wrapping_add(36448_i64));
            return Some(if ((l.v10.wrapping_add(36448_i64)) == -2_i64) { 106 } else { 107 });
        }
        106 => {
            let _ = sub_119f360(&[0_i64, l.v450, l.v456, l.a7]);
            let _ = memcpy(&[(l.v10.wrapping_add(36448_i64)), 0_i64, 1928_i64]);
            return Some(107);
        }
        107 => {
            l.result = sub_118e880(&[(l.v10.wrapping_add(36448_i64)), l.v450, l.v456, (l.v10.wrapping_add(12080_i64)), l.v449]);
            return Some(if ((l.v10.wrapping_add(36664_i64)) == 0_i64) { 108 } else { 110 });
        }
        108 => {
            l._ret = l.result;
            return None;
        }
        109 => {
            return Some(110);
        }
        110 => {
            l.result = (l.v10.wrapping_add(36656_i64));
            return Some(if ((l.result.wrapping_add(16_i64)) == 0_i64) { 111 } else { 113 });
        }
        111 => {
            l._ret = l.result;
            return None;
        }
        112 => {
            return Some(113);
        }
        113 => {
            return Some(123);
        }
        114 => {
            l.v422 = l.v463;
            l.v423 = (l.v10.wrapping_add(77456_i64));
            return Some(if ((l.v10.wrapping_add(77456_i64)) == -2_i64) { 115 } else { 116 });
        }
        115 => {
            let _ = sub_119f360(&[0_i64, l.v450, l.v456, l.a7]);
            let _ = memcpy(&[(l.v10.wrapping_add(77456_i64)), 0_i64, 1928_i64]);
            return Some(116);
        }
        116 => {
            l.result = sub_118e880(&[(l.v10.wrapping_add(77456_i64)), l.v450, l.v456, (l.v10.wrapping_add(70304_i64)), l.v449]);
            return Some(if ((l.v10.wrapping_add(77672_i64)) == 0_i64) { 117 } else { 119 });
        }
        117 => {
            l._ret = l.result;
            return None;
        }
        118 => {
            return Some(119);
        }
        119 => {
            l.result = (l.v10.wrapping_add(77664_i64));
            return Some(if ((l.result.wrapping_add(16_i64)) == 0_i64) { 120 } else { 122 });
        }
        _ => None,
    }
}

// split-helper 4/30 | addr=0x7bfb60 | source=crates/kr-app/src/play/mod.rs:2199 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7bfb60_part3(l: &mut Locals7BFB60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_119dd80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b71920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b9e4b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ba5f00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ca1ad0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l._ret = l.result;
            return None;
        }
        121 => {
            return Some(122);
        }
        122 => {
            return Some(123);
        }
        123 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 1_i64);
            l._ret = sub_119dd80(&[l.v423, l.v450, l.v449, l.v9, l.v422, 0_i64]);
            return None;
        }
        124 => {
            return Some(125);
        }
        125 => {
            return Some(126);
        }
        126 => {
            let _ = sub_b68e70(&[0_i64, 0_i64, 8_i64]);
            let _ = sub_ca1ad0(&[l.v356, l.v449, l.v9, 0_i64]);
            let _ = sub_b71920(&[0_i64]);
            return Some(71);
        }
        127 => {
            return Some(128);
        }
        128 => {
            return Some(129);
        }
        129 => {
            l.v365 = (0_i64.wrapping_add(l.v10));
            return Some(if (l.v365 == -1_i64) { 130 } else { 132 });
        }
        130 => {
            return Some(31);
        }
        131 => {
            return Some(132);
        }
        132 => {
            return Some(47);
        }
        133 => {
            return Some(134);
        }
        134 => {
            return Some(if (((l.v358 as i64) & 1_i64) == 0_i64) { 135 } else { 137 });
        }
        135 => {
            return Some(129);
        }
        136 => {
            return Some(137);
        }
        137 => {
            l.s1f = ((l.v10.wrapping_add(54720_i64)) as f64);
            let _ = ((l.v579.wrapping_add(0_i64)), (l.v10.wrapping_add(54728_i64)));
            l.v366 = (sub_b68380(&[l.a1]) as f64);
            l.v7 = (((((l.v7 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v14 = ((if ((l.v10.wrapping_add(57429_i64)) == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = ((l.v452 as i64), (l.v366 as i64));
            return Some(if ((l.v14 as i64) != 0_i64) { 138 } else { 172 });
        }
        138 => {
            return Some(if ((l.v10.wrapping_add(6516_i64)) < 3_i64) { 139 } else { 140 });
        }
        139 => {
            l.v7 = (((((l.v7 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(171);
        }
        140 => {
            l.v458 = l.v9;
            l.v367 = (l.v10.wrapping_add(704_i64));
            return Some(if ((l.v367 != 0_i64) && ((l.v10.wrapping_add(760_i64)) != 0_i64)) { 141 } else { 169 });
        }
        141 => {
            l.v368 = (l.v10.wrapping_add(696_i64));
            l.v369 = ((27_i64.wrapping_mul(l.v367)).wrapping_add((l.v368.wrapping_add(l.v367))));
            l.v442 = ((l.v10.wrapping_add(736_i64)) as u64);
            l.v446 = ((l.v10.wrapping_add(744_i64)) as u64);
            let _ = ((l.v453 as i64), (l.v10.wrapping_add(48_i64)));
            return Some(142);
        }
        142 => {
            return Some(if (2_i64 != 0_i64) { 143 } else { 168 });
        }
        143 => {
            l.v370 = (l.v368.wrapping_add(28_i64));
            let _ = ((0_i64.wrapping_add(0_i64)), -3750763034362895579_i64);
            let _ = sub_b9e4b0(&[l.v368, 0_i64]);
            l.v371 = (0_i64.wrapping_add(0_i64));
            let _ = (0_i64, ((0_i64.wrapping_add(0_i64)).wrapping_shr((57_i64 as u32))));
            l.v373 = (_mm_cvtsi32_si128(&[((0_i64.wrapping_add(0_i64)).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v374 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v373 as i64), (l.v373 as i64)]), 0_i64]), 68_i64]) as i128);
            l.i = 0_i64;
            return Some(144);
        }
        144 => {
            return Some(if true { 145 } else { 163 });
        }
        145 => {
            l.v376 = ((l.v446 as i64) as u64);
            l.v7 = ((l.v446 as i64) & l.v371);
            l.v377 = (_mm_loadu_si128(&[((l.v442 as i64).wrapping_add(l.v7))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v377 as i64), (l.v374 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 147 } else { 158 });
        }
        146 => {
            l.i = (l.i as i64).wrapping_add(16_i64);
            return Some(144);
        }
        147 => {
            l.v451 = ((l.v374 as i64) as i128);
            l.v448 = l.i;
            l.v457 = ((l.v377 as i64) as i128);
            return Some(148);
        }
        148 => {
            return Some(if true { 149 } else { 156 });
        }
        149 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v379 = ((l.v376 as i64) as u64);
            return Some(if (sub_ba5f00(&[l.v368, ((-28_i64.wrapping_mul(((l.v376 as i64) & (l.v7.wrapping_add(0_i64))))).wrapping_add(((l.v442 as i64).wrapping_sub(28_i64))))]) != 0_i64) { 150 } else { 152 });
        }
        150 => {
            return Some(156);
        }
        151 => {
            return Some(152);
        }
        152 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            l.v376 = ((l.v379 as i64) as u64);
            l.v370 = (l.v368.wrapping_add(28_i64));
            l.v374 = (_mm_load_si128(&[(l.v451 as i64)]) as i128);
            l.i = l.v448;
            l.v377 = (_mm_load_si128(&[(l.v457 as i64)]) as i128);
            return Some(if (0_i64 == 0_i64) { 153 } else { 155 });
        }
        153 => {
            return Some(159);
        }
        154 => {
            return Some(155);
        }
        155 => {
            return Some(148);
        }
        156 => {
            l.v7 = (((((l.v7 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            l.v9 = l.v458;
            l.v356 = (l.v453 as i64);
            return Some(173);
        }
        157 => {
            return Some(158);
        }
        158 => {
            return Some(159);
        }
        159 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v377 as i64), -1_i64])]));
            return Some(if (0_i64 != 0_i64) { 160 } else { 162 });
        }
        _ => None,
    }
}

// split-helper 5/30 | addr=0x7bfb60 | source=crates/kr-app/src/play/mod.rs:2199 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7bfb60_part4(l: &mut Locals7BFB60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b71920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c3a5b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cbef20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(163);
        }
        161 => {
            return Some(162);
        }
        162 => {
            l.v371 = (l.i.wrapping_add((l.v7.wrapping_add(16_i64))));
            return Some(144);
        }
        163 => {
            l.v368 = l.v370;
            l.v14 = ((if (l.v370 == l.v369) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v356 = (l.v453 as i64);
            return Some(if (!((l.v14 as i64) != 0_i64)) { 164 } else { 166 });
        }
        164 => {
            return Some(142);
        }
        165 => {
            return Some(166);
        }
        166 => {
            return Some(168);
        }
        167 => {
            return Some(142);
        }
        168 => {
            l.v9 = l.v458;
            l.v7 = (((((l.v7 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(170);
        }
        169 => {
            l.v9 = l.v458;
            return Some(170);
        }
        170 => {
            return Some(171);
        }
        171 => {
            return Some(172);
        }
        172 => {
            return Some(173);
        }
        173 => {
            let _ = sub_b68e70(&[0_i64, 0_i64, 14_i64]);
            return Some(if (sub_cbef20(&[l.v356]) != 0_i64) { 174 } else { 175 });
        }
        174 => {
            l.v388 = l.a1;
            l.v389 = (l.a1.wrapping_add(760_i64));
            return Some(188);
        }
        175 => {
            let _ = ((l.v442 as i64), sub_b68380(&[l.v387]));
            l.v388 = l.a1;
            l.v389 = (l.a1.wrapping_add(5568_i64));
            return Some(if (l.v389 != 0_i64) { 176 } else { 186 });
        }
        176 => {
            return Some(177);
        }
        177 => {
            return Some(if true { 178 } else { 185 });
        }
        178 => {
            let _ = ((l.a1.wrapping_add(5568_i64)), (l.v389.wrapping_sub(1_i64)));
            l.v390 = (l.a1.wrapping_add(5560_i64));
            l.v391 = (l.v389.wrapping_add(((27_i64.wrapping_mul((l.v389.wrapping_sub(1_i64)))).wrapping_sub(1_i64))));
            l.v392 = ((l.v390.wrapping_add(l.v391)) as i128);
            let _ = (((0_i64.wrapping_add(1_i64)).wrapping_add(4_i64)), _mm_loadu_si128(&[(l.v390.wrapping_add((l.v391.wrapping_add(12_i64))))]));
            let _ = (0_i64, (l.v392 as i64));
            let _ = sub_c3a5b0(&[(l.a1.wrapping_add(624_i64)), 0_i64]);
            l.v394 = (sub_b68380(&[l.v393]) as f64);
            l.v389 = (l.a1.wrapping_add(5568_i64));
            return Some(if (((l.v394 as i64).wrapping_sub((l.v442 as i64))) > ((16.0_f64).to_bits() as i64)) { 179 } else { 181 });
        }
        179 => {
            return Some(185);
        }
        180 => {
            return Some(181);
        }
        181 => {
            return Some(if (l.v389 == 0_i64) { 182 } else { 184 });
        }
        182 => {
            l.v389 = 0_i64;
            return Some(185);
        }
        183 => {
            return Some(184);
        }
        184 => {
            return Some(177);
        }
        185 => {
            l.v388 = l.a1;
            return Some(187);
        }
        186 => {
            l.v389 = 0_i64;
            return Some(187);
        }
        187 => {
            return Some(188);
        }
        188 => {
            l.v395 = ((if (l.v389 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = sub_b71920(&[0_i64]);
            l.v397 = ((l.v388.wrapping_add(57429_i64)) as i8);
            return Some(if ((l.v397 as i64) != 0_i64) { 189 } else { 190 });
        }
        189 => {
            l.v395 = (l.v7 != 0_i64);
            return Some(190);
        }
        190 => {
            return Some(if ((((l.v452 as i64).wrapping_sub((l.s1f as i64))) <= ((5000.0_f64).to_bits() as i64)) && (!((l.v395 as i64) != 0_i64))) { 191 } else { 194 });
        }
        191 => {
            return Some(192);
        }
        192 => {
            l.v10 = l.a1;
            return Some(129);
        }
        193 => {
            return Some(194);
        }
        194 => {
            l.v442 = ((((((l.v442 as i64) >> 32) << 32) | ((l.v7 as u32) as i64))) as u64);
            l.v402 = l.v9;
            return Some(if ((((l.a1.wrapping_add(1922_i64)) != 0_i64) || ((l.a1.wrapping_add(1924_i64)) == 0_i64)) && (({ l.v403 = (l.a1.wrapping_add(5568_i64)); (l.v403 as i64) }) != 0_i64)) { 195 } else { 198 });
        }
        195 => {
            l.v404 = (l.a1.wrapping_add(5568_i64));
            return Some(196);
        }
        196 => {
            let _ = ((l.a1.wrapping_add(5568_i64)), (l.v404.wrapping_sub(1_i64)));
            l.v405 = (l.a1.wrapping_add(5560_i64));
            l.v406 = (l.v404.wrapping_add(((27_i64.wrapping_mul((l.v404.wrapping_sub(1_i64)))).wrapping_sub(1_i64))));
            l.v407 = ((l.v405.wrapping_add(l.v406)) as i128);
            let _ = (((0_i64.wrapping_add(1_i64)).wrapping_add(4_i64)), (l.v405.wrapping_add((l.v406.wrapping_add(12_i64)))));
            let _ = (0_i64, (l.v407 as i64));
            let _ = sub_c3a5b0(&[(l.a1.wrapping_add(624_i64)), 0_i64]);
            l.v404 = (l.a1.wrapping_add(5568_i64));
            return Some(if (l.v404 != 0_i64) { 196 } else { 197 });
        }
        197 => {
            l.v397 = ((l.a1.wrapping_add(57429_i64)) as i8);
            return Some(199);
        }
        198 => {
            l.v403 = 0_i64;
            return Some(199);
        }
        199 => {
            l.src = l.v403;
            let _ = ((l.a1.wrapping_add(54712_i64)), 0_i64);
            return Some(if ((l.v397 as i64) != 0_i64) { 200 } else { 208 });
        }
        _ => None,
    }
}

// split-helper 6/30 | addr=0x7bfb60 | source=crates/kr-app/src/play/mod.rs:2199 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7bfb60_part5(l: &mut Locals7BFB60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_600450 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            let _ = ((l.a1.wrapping_add(57429_i64)), 0_i64);
            l.v9 = l.v402;
            return Some(if (0_i64 <= 2_i64) { 201 } else { 203 });
        }
        201 => {
            return Some(192);
        }
        202 => {
            return Some(203);
        }
        203 => {
            let _ = (l.dest, (sub_b68380(&[l.v396]).wrapping_sub((l.s1f as i64))));
            let _ = ((l.v408 as i64), 1_i64);
            return Some(if ((l.v442 as i64) == 0_i64) { 204 } else { 205 });
        }
        204 => {
            l.v408 = (0_i64 as f64);
            return Some(205);
        }
        205 => {
            l.v409 = 41_i64;
            return Some(if ((l.v442 as i64) != 0_i64) { 206 } else { 207 });
        }
        206 => {
            l.v409 = 0_i64;
            return Some(207);
        }
        207 => {
            l.v509 = ((l.v408 as i64) as f64);
            let _ = (l.v510, l.v409);
            let _ = ((0_i64.wrapping_add(0_i64)), l.dest);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v509 as i64));
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 12_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), 12_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            l.v410 = 0_i64;
            l.v411 = 0_i64;
            l.p_ptr = 0_i64;
            return Some(212);
        }
        208 => {
            l.v9 = l.v402;
            return Some(if (0_i64 <= 2_i64) { 209 } else { 211 });
        }
        209 => {
            return Some(192);
        }
        210 => {
            return Some(211);
        }
        211 => {
            l.v509 = ((sub_b68380(&[l.v396]).wrapping_sub((l.s1f as i64))) as f64);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v579);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v509 as i64));
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), l.src);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 12_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), 12_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            l.v410 = 0_i64;
            l.v411 = 0_i64;
            l.p_ptr = 0_i64;
            return Some(212);
        }
        212 => {
            let _ = sub_600450(&[l.v410, l.v411, 3_i64, l.p_ptr]);
            l.v10 = l.a1;
            l.v365 = (0_i64.wrapping_add(l.a1));
            return Some(if (l.v365 == -1_i64) { 213 } else { 215 });
        }
        213 => {
            return Some(31);
        }
        214 => {
            return Some(215);
        }
        215 => {
            return Some(47);
        }
        216 => {
            return Some(217);
        }
        217 => {
            l.v458 = l.a5;
            return Some(if ((l.a1.wrapping_add(57407_i64)) == 0_i64) { 218 } else { 220 });
        }
        218 => {
            return Some(401);
        }
        219 => {
            return Some(220);
        }
        220 => {
            return Some(if ((l.a1.wrapping_add(42672_i64)) == 1_i64) { 221 } else { 397 });
        }
        221 => {
            l.v11 = ((l.a1.wrapping_add(42656_i64)).wrapping_sub(4616_i64));
            l.v12 = (4616_i64.wrapping_mul((l.a1.wrapping_add(42664_i64))));
            return Some(222);
        }
        222 => {
            return Some(if (l.v12 == 0_i64) { 223 } else { 228 });
        }
        223 => {
            l.v13 = 0_i64;
            l.v15 = (0_i64.wrapping_add(l.a1));
            return Some(if (l.v15 == 0_i64) { 224 } else { 226 });
        }
        224 => {
            return Some(401);
        }
        225 => {
            return Some(226);
        }
        226 => {
            return Some(233);
        }
        227 => {
            return Some(228);
        }
        228 => {
            l.v13 = (l.v11.wrapping_add(4616_i64));
            l.v12 = (l.v12 as i64).wrapping_sub(4616_i64);
            l.v14 = ((if ((l.v11.wrapping_add(9144_i64)) == (l.a1.wrapping_add(42676_i64))) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v11 = (l.v11 as i64).wrapping_add(4616_i64);
            return Some(if (!((l.v14 as i64) != 0_i64)) { 222 } else { 229 });
        }
        229 => {
            l.v15 = (0_i64.wrapping_add(l.a1));
            return Some(if (l.v15 == 0_i64) { 230 } else { 232 });
        }
        230 => {
            return Some(401);
        }
        231 => {
            return Some(232);
        }
        232 => {
            return Some(233);
        }
        233 => {
            l.v16 = (l.a1.wrapping_add(69752_i64));
            l.s1 = (l.v16.wrapping_add((208_i64.wrapping_mul(l.v15))));
            l.v448 = (l.a1.wrapping_add(39040_i64));
            let _ = (((l.v457 as i64).wrapping_add(0_i64)), (l.a1.wrapping_add(39048_i64)));
            l.v445 = (l.a1.wrapping_add(39056_i64));
            let _ = ((l.v453 as i64), (l.a1.wrapping_add(39016_i64)));
            let _ = (((l.v451 as i64).wrapping_add(0_i64)), (l.a1.wrapping_add(39024_i64)));
            l.v442 = ((l.a1.wrapping_add(60512_i64)) as u64);
            let _ = ((l.v452 as i64), l.v13);
            return Some(234);
        }
        234 => {
            return Some(if true { 235 } else { 362 });
        }
        235 => {
            l.v17 = ((l.v16.wrapping_add(152_i64)) as f64);
            return Some(if ((l.v17 as i64) == ((0.0_f64).to_bits() as i64)) { 236 } else { 238 });
        }
        236 => {
            return Some(362);
        }
        237 => {
            return Some(238);
        }
        238 => {
            return Some(if ((l.v17 as i64) == ((1.0_f64).to_bits() as i64)) { 239 } else { 274 });
        }
        239 => {
            return Some(if (l.v13 != 0_i64) { 240 } else { 273 });
        }
        _ => None,
    }
}

// split-helper 7/30 | addr=0x7bfb60 | source=crates/kr-app/src/play/mod.rs:2199 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7bfb60_part6(l: &mut Locals7BFB60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a07480 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_aea3c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            l.v26 = (l.v16.wrapping_add(72_i64));
            return Some(if (l.v26 != -1_i64) { 241 } else { 268 });
        }
        241 => {
            l.v27 = ((l.v26 ^ -9223372036854775808_i64) as u64);
            return Some(if (l.v26 >= 0_i64) { 242 } else { 243 });
        }
        242 => {
            l.v27 = (1_i64 as u64);
            return Some(243);
        }
        243 => {
            return Some(if ((l.v27 as i64) != 0_i64) { 244 } else { 262 });
        }
        244 => {
            return Some(if ((l.v27 as i64) == 1_i64) { 245 } else { 254 });
        }
        245 => {
            l.v7 = (l.v16.wrapping_add(88_i64));
            return Some(if (l.v7 != 0_i64) { 246 } else { 251 });
        }
        246 => {
            l.v28 = (l.v16.wrapping_add(80_i64));
            l.v29 = malloc(&[(l.v16.wrapping_add(88_i64))]);
            return Some(if (l.v29 == 0_i64) { 247 } else { 249 });
        }
        247 => {
            return Some(393);
        }
        248 => {
            return Some(249);
        }
        249 => {
            l.v30 = l.v29;
            l.v31 = l.v29;
            l.v32 = l.v28;
            return Some(260);
        }
        250 => {
            return Some(251);
        }
        251 => {
            let _ = sub_aea3c0(&[0_i64, l.v13, 1_i64, 0_i64]);
            return Some(252);
        }
        252 => {
            let _ = ((0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (0_i64, _mm_loadu_si128(&[0_i64]));
            l.v8 = (0_i64.wrapping_add(0_i64));
            return Some(345);
        }
        253 => {
            return Some(254);
        }
        254 => {
            l.v54 = ((l.v16.wrapping_add(80_i64)) as u8);
            l.v7 = ((l.v54 as i64) ^ 5_i64);
            l.v55 = malloc(&[l.v7]);
            return Some(if (l.v55 == 0_i64) { 255 } else { 257 });
        }
        255 => {
            return Some(393);
        }
        256 => {
            return Some(257);
        }
        257 => {
            l.v30 = l.v55;
            l.v32 = 0_i64;
            return Some(if ((l.v54 as i64) != 0_i64) { 258 } else { 259 });
        }
        258 => {
            l.v32 = 0_i64;
            return Some(259);
        }
        259 => {
            l.v31 = l.v55;
            return Some(260);
        }
        260 => {
            let _ = memcpy(&[l.v31, l.v32, l.v7]);
            l.v49 = l.v13;
            l.v50 = l.v30;
            l.v48 = l.v7;
            return Some(261);
        }
        261 => {
            let _ = sub_aea3c0(&[0_i64, l.v49, l.v50, l.v48]);
            return Some(266);
        }
        262 => {
            l.v52 = ((l.v16.wrapping_add(80_i64)) as f64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 1_i64);
            l.v7 = 0_i64;
            let _ = sub_a07480(&[0_i64, (l.v52 as i64)]);
            l.v30 = (0_i64.wrapping_add(1_i64));
            l.v53 = (0_i64.wrapping_add(0_i64));
            let _ = sub_aea3c0(&[0_i64, l.v13, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            return Some(if (l.v53 == 0_i64) { 263 } else { 265 });
        }
        263 => {
            return Some(252);
        }
        264 => {
            return Some(265);
        }
        265 => {
            return Some(266);
        }
        266 => {
            let _ = free(&[l.v30]);
            return Some(252);
        }
        267 => {
            return Some(268);
        }
        268 => {
            l.v47 = malloc(&[9_i64]);
            return Some(if (l.v47 == 0_i64) { 269 } else { 271 });
        }
        269 => {
            return Some(392);
        }
        270 => {
            return Some(271);
        }
        271 => {
            l.v30 = l.v47;
            let _ = (l.v47, 7308895133777555061_i64);
            let _ = ((l.v47.wrapping_add(8_i64)), 100_i64);
            l.v48 = 9_i64;
            l.v49 = l.v13;
            l.v50 = l.v47;
            return Some(261);
        }
        272 => {
            return Some(273);
        }
        273 => {
            return Some(358);
        }
        274 => {
            return Some(if ((l.v17 as i64) == ((2.0_f64).to_bits() as i64)) { 275 } else { 357 });
        }
        275 => {
            l.v33 = (l.v16.wrapping_add(72_i64));
            return Some(if (l.v33 == -1_i64) { 276 } else { 283 });
        }
        276 => {
            l.v51 = malloc(&[9_i64]);
            return Some(if (l.v51 == 0_i64) { 277 } else { 279 });
        }
        277 => {
            return Some(392);
        }
        278 => {
            return Some(279);
        }
        279 => {
            l.v39 = l.v51;
            let _ = (l.v51, 7308895133777555061_i64);
            let _ = ((l.v51.wrapping_add(8_i64)), 100_i64);
            l.v7 = 9_i64;
            l.v36 = (0_i64 as i32);
            return Some(if (l.v448 == 0_i64) { 280 } else { 282 });
        }
        _ => None,
    }
}

// split-helper 8/30 | addr=0x7bfb60 | source=crates/kr-app/src/play/mod.rs:2199 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7bfb60_part7(l: &mut Locals7BFB60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a07480 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a15f70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(295);
        }
        281 => {
            return Some(282);
        }
        282 => {
            return Some(317);
        }
        283 => {
            l.v34 = ((l.v33 ^ -9223372036854775808_i64) as u64);
            l.v35 = ((if (l.v33 < 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v36 = (1_i64 as i32);
            return Some(if (!((l.v35 as i64) != 0_i64)) { 284 } else { 285 });
        }
        284 => {
            l.v34 = (1_i64 as u64);
            return Some(285);
        }
        285 => {
            return Some(if ((l.v34 as i64) != 0_i64) { 286 } else { 312 });
        }
        286 => {
            return Some(if ((l.v34 as i64) == 1_i64) { 287 } else { 301 });
        }
        287 => {
            l.v7 = (l.v16.wrapping_add(88_i64));
            return Some(if (l.v7 != 0_i64) { 288 } else { 293 });
        }
        288 => {
            l.v37 = (l.v16.wrapping_add(80_i64));
            l.v38 = malloc(&[(l.v16.wrapping_add(88_i64))]);
            return Some(if (l.v38 == 0_i64) { 289 } else { 291 });
        }
        289 => {
            return Some(393);
        }
        290 => {
            return Some(291);
        }
        291 => {
            l.v39 = l.v38;
            l.v40 = l.v38;
            l.v41 = l.v37;
            return Some(307);
        }
        292 => {
            return Some(293);
        }
        293 => {
            l.v39 = (0_i64.wrapping_add(1_i64));
            l.v36 = ((((((l.v36 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as i32);
            l.v7 = 0_i64;
            return Some(if (l.v448 == 0_i64) { 294 } else { 300 });
        }
        294 => {
            return Some(295);
        }
        295 => {
            let _ = ((0_i64.wrapping_add(0_i64)), -1_i64);
            return Some(if ((l.v36 as i64) == 0_i64) { 296 } else { 298 });
        }
        296 => {
            return Some(342);
        }
        297 => {
            return Some(298);
        }
        298 => {
            return Some(344);
        }
        299 => {
            return Some(300);
        }
        300 => {
            return Some(311);
        }
        301 => {
            l.v57 = ((l.v16.wrapping_add(80_i64)) as u8);
            l.v7 = ((l.v57 as i64) ^ 5_i64);
            l.v58 = malloc(&[l.v7]);
            return Some(if (l.v58 == 0_i64) { 302 } else { 304 });
        }
        302 => {
            return Some(393);
        }
        303 => {
            return Some(304);
        }
        304 => {
            l.v39 = l.v58;
            l.v41 = 0_i64;
            return Some(if ((l.v57 as i64) != 0_i64) { 305 } else { 306 });
        }
        305 => {
            l.v41 = 0_i64;
            return Some(306);
        }
        306 => {
            l.v40 = l.v58;
            return Some(307);
        }
        307 => {
            let _ = memcpy(&[l.v40, l.v41, l.v7]);
            l.v36 = (0_i64 as i32);
            return Some(if (l.v448 == 0_i64) { 308 } else { 310 });
        }
        308 => {
            return Some(295);
        }
        309 => {
            return Some(310);
        }
        310 => {
            return Some(311);
        }
        311 => {
            return Some(316);
        }
        312 => {
            l.v56 = ((l.v16.wrapping_add(80_i64)) as f64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 1_i64);
            let _ = sub_a07480(&[0_i64, (l.v56 as i64)]);
            l.v7 = (0_i64.wrapping_add(2_i64));
            l.v39 = (0_i64.wrapping_add(1_i64));
            l.v36 = ((((((l.v36 as i64) >> 8) << 8) | (((if ((0_i64.wrapping_add(0_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) as u8) as i64))) as i32);
            return Some(if (l.v448 == 0_i64) { 313 } else { 315 });
        }
        313 => {
            return Some(295);
        }
        314 => {
            return Some(315);
        }
        315 => {
            return Some(316);
        }
        316 => {
            return Some(317);
        }
        317 => {
            l.v446 = ((((((l.v446 as i64) >> 32) << 32) | (((l.v36 as i64) as u32) as i64))) as u64);
            l.v59 = (sub_a15f70(&[((l.v457 as i64).wrapping_add(0_i64)), l.v445, l.v39, l.v7]) as u64);
            l.v60 = (_mm_cvtsi32_si128(&[((l.v59 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v61 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v60 as i64), (l.v60 as i64)]), 0_i64]), 68_i64]) as i128);
            l.j = (0_i64 as u64);
            return Some(318);
        }
        318 => {
            return Some(if true { 319 } else { 328 });
        }
        319 => {
            l.v63 = (((l.v451 as i64).wrapping_add(0_i64)) & (l.v59 as i64));
            let _ = ((((0_i64 as u64) >> 32) as i64), DWORD1(&[(l.v453 as i64)]));
            l.v65 = (_mm_loadu_si128(&[((l.v453 as i64).wrapping_add(l.v63))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v65 as i64), (l.v61 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 321 } else { 323 });
        }
        _ => None,
    }
}

// split-helper 9/30 | addr=0x7bfb60 | source=crates/kr-app/src/play/mod.rs:2199 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7bfb60_part8(l: &mut Locals7BFB60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_10c1e20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_114d430 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_116dcd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1188430 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_118aa30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b765a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            l.j = ((l.j as i64).wrapping_add(16_i64) as u64);
            return Some(318);
        }
        321 => {
            return Some(328);
        }
        322 => {
            return Some(323);
        }
        323 => {
            return Some(324);
        }
        324 => {
            l.v10 = l.a1;
            l.v36 = ((((((l.v36 as i64) >> 8) << 8) | (((l.v446 as i64) as u8) as i64))) as i32);
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v65 as i64), -1_i64])]) != 0_i64) { 325 } else { 327 });
        }
        325 => {
            return Some(295);
        }
        326 => {
            return Some(327);
        }
        327 => {
            l.v59 = (((l.j as i64).wrapping_add((l.v63.wrapping_add(16_i64)))) as u64);
            return Some(318);
        }
        328 => {
            l.v447 = (l.v63 as u64);
            l.v454 = ((l.v61 as i64) as i128);
            l.size = ((l.j as i64) as u64);
            l.v459 = ((l.v65 as i64) as i128);
            return Some(329);
        }
        329 => {
            return Some(if true { 330 } else { 337 });
        }
        330 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, ((((l.v451 as i64).wrapping_add(0_i64)) & (l.v63.wrapping_add(0_i64))).wrapping_shl((6_i64 as u32))));
            l.v67 = ((l.v453 as i64).wrapping_sub(0_i64));
            return Some(if ((l.v7 == ((l.v453 as i64).wrapping_sub((0_i64.wrapping_sub(48_i64))))) && (bcmp(&[l.v39, (l.v67.wrapping_sub(56_i64)), l.v7]) == 0_i64)) { 331 } else { 333 });
        }
        331 => {
            return Some(337);
        }
        332 => {
            return Some(333);
        }
        333 => {
            l.v68 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v68 = ((((((l.v68 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            l.v14 = ((if ((l.v68 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (0_i64, (l.v68 as i64));
            l.v63 = (l.v447 as i64);
            l.v61 = (_mm_load_si128(&[(l.v454 as i64)]) as i128);
            l.j = ((l.size as i64) as u64);
            l.v65 = (_mm_load_si128(&[(l.v459 as i64)]) as i128);
            return Some(if ((l.v14 as i64) != 0_i64) { 334 } else { 336 });
        }
        334 => {
            return Some(324);
        }
        335 => {
            return Some(336);
        }
        336 => {
            return Some(329);
        }
        337 => {
            l.v10 = l.a1;
            l.v36 = ((((((l.v36 as i64) >> 8) << 8) | (((l.v446 as i64) as u8) as i64))) as i32);
            return Some(if ((l.v67.wrapping_sub(40_i64)) == -9223372036854775808_i64) { 338 } else { 340 });
        }
        338 => {
            return Some(295);
        }
        339 => {
            return Some(340);
        }
        340 => {
            let _ = sub_b765a0(&[0_i64]);
            return Some(if ((l.v446 as i64) == 0_i64) { 341 } else { 343 });
        }
        341 => {
            return Some(342);
        }
        342 => {
            let _ = free(&[l.v39]);
            return Some(343);
        }
        343 => {
            return Some(344);
        }
        344 => {
            l.v8 = (0_i64.wrapping_add(0_i64));
            return Some(345);
        }
        345 => {
            return Some(if (l.v8 != -1_i64) { 346 } else { 356 });
        }
        346 => {
            l.v43 = (0_i64.wrapping_add(2_i64));
            l.v7 = (0_i64.wrapping_add(1_i64));
            return Some(if (((l.v16.wrapping_add(200_i64)) == (0_i64.wrapping_add(2_i64))) && (bcmp(&[(l.v16.wrapping_add(192_i64)), (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]) == 0_i64)) { 347 } else { 350 });
        }
        347 => {
            l.v10 = l.a1;
            return Some(if (l.v8 != 0_i64) { 348 } else { 349 });
        }
        348 => {
            let _ = free(&[l.v7]);
            return Some(349);
        }
        349 => {
            return Some(355);
        }
        350 => {
            return Some(if ((sub_10c1e20(&[(l.v16.wrapping_add(8_i64)), (l.v16.wrapping_add(16_i64))]) == 1_i64) && ((sub_118aa30(&[(l.v442 as i64), (l.v44 as i64)]) & 1_i64) != 0_i64)) { 351 } else { 352 });
        }
        351 => {
            l.v46 = ((l.v45 as i64) as u32);
            let _ = sub_1188430(&[l.v443, (l.v45 as i64), l.v7, l.v43]);
            l.v13 = (l.v452 as i64);
            let _ = sub_116dcd0(&[l.v443, (l.v46 as i64), 0_i64, 9_i64, l.v7, l.v43]);
            let _ = sub_114d430(&[(l.v442 as i64), (l.v46 as i64), 37_i64]);
            let _ = ((l.a1.wrapping_add(64577_i64)), 1_i64);
            let _ = ((l.a1.wrapping_add(64530_i64)), 16_i64);
            return Some(352);
        }
        352 => {
            return Some(if ((l.v16.wrapping_add(184_i64)) != 0_i64) { 353 } else { 354 });
        }
        353 => {
            let _ = free(&[(l.v16.wrapping_add(192_i64))]);
            return Some(354);
        }
        354 => {
            let _ = ((l.v16.wrapping_add(184_i64)), l.v8);
            let _ = ((l.v16.wrapping_add(192_i64)), l.v7);
            let _ = ((l.v16.wrapping_add(200_i64)), l.v43);
            l.v10 = l.a1;
            return Some(355);
        }
        355 => {
            return Some(356);
        }
        356 => {
            return Some(357);
        }
        357 => {
            return Some(358);
        }
        358 => {
            l.v16 = (l.v16 as i64).wrapping_add(208_i64);
            return Some(if (l.v16 == l.s1) { 359 } else { 361 });
        }
        359 => {
            return Some(401);
        }
        _ => None,
    }
}

// split-helper 10/30 | addr=0x7bfb60 | source=crates/kr-app/src/play/mod.rs:2199 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7bfb60_part9(l: &mut Locals7BFB60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_a07480 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            return Some(361);
        }
        361 => {
            return Some(234);
        }
        362 => {
            l.v18 = (l.v16.wrapping_add(72_i64));
            return Some(if (l.v18 != -1_i64) { 363 } else { 389 });
        }
        363 => {
            l.v19 = ((l.v18 ^ -9223372036854775808_i64) as u64);
            return Some(if (l.v18 >= 0_i64) { 364 } else { 365 });
        }
        364 => {
            l.v19 = (1_i64 as u64);
            return Some(365);
        }
        365 => {
            return Some(if ((l.v19 as i64) != 0_i64) { 366 } else { 383 });
        }
        366 => {
            return Some(if ((l.v19 as i64) == 1_i64) { 367 } else { 374 });
        }
        367 => {
            l.v8 = (l.v16.wrapping_add(88_i64));
            return Some(if (l.v8 != 0_i64) { 368 } else { 373 });
        }
        368 => {
            l.v20 = (l.v16.wrapping_add(80_i64));
            l.v21 = malloc(&[(l.v16.wrapping_add(88_i64))]);
            return Some(if (l.v21 == 0_i64) { 369 } else { 371 });
        }
        369 => {
            return Some(1130);
        }
        370 => {
            return Some(371);
        }
        371 => {
            l.v22 = l.v20;
            l.v23 = l.v21;
            let _ = memcpy(&[l.v21, l.v22, l.v8]);
            l.v24 = l.v23;
            l.v25 = l.v8;
            return Some(385);
        }
        372 => {
            return Some(373);
        }
        373 => {
            return Some(382);
        }
        374 => {
            return Some(if ((l.v16.wrapping_add(80_i64)) != 0_i64) { 375 } else { 381 });
        }
        375 => {
            l.v24 = malloc(&[4_i64]);
            return Some(if (l.v24 == 0_i64) { 376 } else { 378 });
        }
        376 => {
            return Some(391);
        }
        377 => {
            return Some(378);
        }
        378 => {
            let _ = (l.v24, 1702195828_i64);
            return Some(379);
        }
        379 => {
            l.v8 = 0_i64;
            l.v25 = 4_i64;
            return Some(385);
        }
        380 => {
            return Some(381);
        }
        381 => {
            return Some(382);
        }
        382 => {
            return Some(388);
        }
        383 => {
            l.v42 = ((l.v16.wrapping_add(80_i64)) as f64);
            return Some(if ((l.v42 as i64) != ((0.0_f64).to_bits() as i64)) { 384 } else { 387 });
        }
        384 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 1_i64);
            let _ = sub_a07480(&[0_i64, (l.v42 as i64)]);
            l.v24 = (0_i64.wrapping_add(1_i64));
            l.v8 = (0_i64.wrapping_add(0_i64));
            l.v25 = (0_i64.wrapping_add(2_i64));
            return Some(385);
        }
        385 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v8);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v24);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v25);
            return Some(345);
        }
        386 => {
            return Some(387);
        }
        387 => {
            return Some(388);
        }
        388 => {
            return Some(389);
        }
        389 => {
            l.v24 = malloc(&[4_i64]);
            return Some(if (l.v24 == 0_i64) { 390 } else { 395 });
        }
        390 => {
            return Some(391);
        }
        391 => {
            let _ = sub_16c973(&[1_i64, 4_i64]);
            return Some(392);
        }
        392 => {
            let _ = sub_16c973(&[1_i64, 9_i64]);
            return Some(393);
        }
        393 => {
            let _ = sub_16c973(&[1_i64, l.v7]);
            return Some(1130);
        }
        394 => {
            return Some(395);
        }
        395 => {
            let _ = (l.v24, 1954047316_i64);
            return Some(379);
        }
        396 => {
            return Some(397);
        }
        397 => {
            l.v13 = 0_i64;
            l.v15 = (0_i64.wrapping_add(l.a1));
            return Some(if (l.v15 != 0_i64) { 398 } else { 400 });
        }
        398 => {
            return Some(233);
        }
        399 => {
            return Some(400);
        }
        _ => None,
    }
}

// split-helper 11/30 | addr=0x7bfb60 | source=crates/kr-app/src/play/mod.rs:2199 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7bfb60_part10(l: &mut Locals7BFB60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_10c1e20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_114b970 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_114eb00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_116dcd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_118aa30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_130e130 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_702340 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            return Some(401);
        }
        401 => {
            l.v7 = (0_i64.wrapping_add(l.v10));
            l.v69 = l.v443;
            return Some(if (l.v7 == 0_i64) { 402 } else { 404 });
        }
        402 => {
            return Some(838);
        }
        403 => {
            return Some(404);
        }
        404 => {
            l.v70 = (l.v10.wrapping_add(82592_i64));
            l.v14 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (((l.v14 as i64) != 0_i64) || ({ let _ = ({ l.v71 = (0_i64.wrapping_add(l.v10)); (l.v71 as i64) }); ({ let _ = ({ l.v72 = l.v71; (l.v72 as i64) }); ({ let _ = ({ l.v14 = ((if (l.v71 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64); (l.v14 as i64) }); ({ let _ = 0_i64; ((l.v14 as i64) != 0_i64) }) }) }) })) { 405 } else { 406 });
        }
        405 => {
            let _ = BUG(&[]);
            return Some(406);
        }
        406 => {
            l.v509 = (l.v71 as f64);
            return Some(if (l.v69 == 2_i64) { 407 } else { 409 });
        }
        407 => {
            let _ = (l.v71, l.v72);
            return Some(835);
        }
        408 => {
            return Some(409);
        }
        409 => {
            l.v73 = (l.v10.wrapping_add(67520_i64));
            return Some(if ((((0_i64.wrapping_add(l.v10)) & (if (l.v73 != 4294967295_i64) { 1_i64 } else { 0_i64 })) == 1_i64) && (({ let _ = ({ l.v74 = ((l.v73 & 16777215_i64) as u64); (l.v74 as i64) }); (({ l.v75 = ((l.v10.wrapping_add(60528_i64)) as u64); (l.v75 as i64) }) > (l.v74 as i64)) }) && (({ let _ = ({ l.v76 = (l.v10.wrapping_add(60520_i64)); (l.v76 as i64) }); ({ let _ = ({ l.v77 = (2184_i64.wrapping_mul((l.v74 as i64))); (l.v77 as i64) }); ((l.v76.wrapping_add((l.v77.wrapping_add(2170_i64)))) == 1_i64) }) }) && ((l.v76.wrapping_add((l.v77.wrapping_add(2175_i64)))) == (((((l.v10.wrapping_add(67520_i64)) as u64) >> 8) as u8) as i64))))) { 410 } else { 434 });
        }
        410 => {
            l.v78 = ((l.v10.wrapping_add(67520_i64)) as i32);
            return Some(411);
        }
        411 => {
            return Some(if ((l.v78 as i64) != (l.v10.wrapping_add(60928_i64))) { 412 } else { 430 });
        }
        412 => {
            l.v79 = (((l.v78 as i64) & 16777215_i64) as u64);
            return Some(if ((l.v75 as i64) <= (l.v79 as i64)) { 413 } else { 415 });
        }
        413 => {
            return Some(1132);
        }
        414 => {
            return Some(415);
        }
        415 => {
            l.v80 = (2184_i64.wrapping_mul((l.v79 as i64)));
            l.v81 = (l.v76.wrapping_add(((2184_i64.wrapping_mul((l.v79 as i64))).wrapping_add(2136_i64))));
            return Some(if (l.v81 != 4294967295_i64) { 416 } else { 428 });
        }
        416 => {
            l.v82 = ((l.v81 & 16777215_i64) as u64);
            return Some(if ((l.v75 as i64) > (l.v82 as i64)) { 417 } else { 427 });
        }
        417 => {
            l.v83 = (2184_i64.wrapping_mul((l.v82 as i64)));
            return Some(if ((l.v76.wrapping_add((l.v83.wrapping_add(2170_i64)))) == 1_i64) { 418 } else { 426 });
        }
        418 => {
            l.v84 = (l.v76.wrapping_add(l.v83));
            return Some(if ((l.v84.wrapping_add(2175_i64)) == ((((l.v81 as u64) >> 24) as u8) as i64)) { 419 } else { 425 });
        }
        419 => {
            l.v85 = ((l.v76.wrapping_add((l.v80.wrapping_add(2160_i64)))) as u64);
            return Some(if ((l.v84.wrapping_add(1728_i64)) > (l.v85 as i64)) { 420 } else { 424 });
        }
        420 => {
            l.v14 = ((if (((l.v84.wrapping_add(1720_i64)).wrapping_add((4_i64.wrapping_mul((l.v85 as i64))))) == (l.v78 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v78 = (l.v81 as i32);
            return Some(if ((l.v14 as i64) != 0_i64) { 421 } else { 423 });
        }
        421 => {
            return Some(411);
        }
        422 => {
            return Some(423);
        }
        423 => {
            return Some(424);
        }
        424 => {
            return Some(425);
        }
        425 => {
            return Some(426);
        }
        426 => {
            return Some(427);
        }
        427 => {
            return Some(428);
        }
        428 => {
            return Some(435);
        }
        429 => {
            return Some(411);
        }
        430 => {
            return Some(if ((l.v10.wrapping_add(67512_i64)) == l.v70) { 431 } else { 433 });
        }
        431 => {
            return Some(832);
        }
        432 => {
            return Some(433);
        }
        433 => {
            return Some(439);
        }
        434 => {
            return Some(435);
        }
        435 => {
            return Some(if ((sub_10c1e20(&[0_i64, 15_i64]) != 1_i64) || (sub_118aa30(&[(l.v10.wrapping_add(60512_i64)), (l.v86 as i64)]) != 1_i64)) { 436 } else { 438 });
        }
        436 => {
            return Some(832);
        }
        437 => {
            return Some(438);
        }
        438 => {
            l.v88 = ((l.v87 as i64) as u32);
            l.v89 = (sub_114eb00(&[l.v69, 0_i64, 3_i64]) as u32);
            let _ = sub_116dcd0(&[l.v69, (l.v89 as i64), 0_i64, 5_i64, 0_i64, 73_i64]);
            let _ = sub_114b970(&[l.v69, (l.v88 as i64), (l.v89 as i64), 4294967295_i64]);
            l.v73 = sub_114eb00(&[l.v69, 0_i64, 3_i64]);
            l.v90 = (l.v89 as i64);
            l.v10 = l.a1;
            let _ = sub_114b970(&[l.v69, l.v90, l.v73, 4294967295_i64]);
            return Some(439);
        }
        439 => {
            let _ = ((l.v460 as i64), l.v71);
            let _ = ((0_i64.wrapping_add(l.v10)), 1_i64);
            let _ = ((l.v10.wrapping_add(67512_i64)), l.v70);
            let _ = ((l.v10.wrapping_add(67520_i64)), l.v73);
            let _ = (((l.v582 as i64).wrapping_add(1_i64)), l.v69);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 8_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 1_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), 1_i64);
            let _ = (((l.v582 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = sub_130e130(&[0_i64, l.v73]);
            l.v487 = ((l.v582 as i64) as i128);
            let _ = (0_i64, 0_i64);
            let _ = (0_i64, 0_i64);
            let _ = (((l.v459 as i64).wrapping_add(0_i64)), (l.v7.wrapping_add(16_i64)));
            let _ = sub_702340(&[0_i64, (l.v7.wrapping_add(16_i64)), 0_i64, 15_i64, (l.v509 as i64), 0_i64]);
            l.si128 = (_mm_load_si128(&[0_i64]) as i128);
            l.v94 = (_mm_load_si128(&[0_i64]) as i128);
            let _ = ((0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(2_i64)));
            l.v582 = (_mm_load_si128(&[(l.v487 as i64)]) as i128);
            let _ = ((0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (0_i64, (l.v94 as i64));
            let _ = (0_i64, (l.si128 as i64));
            return Some(if ((0_i64.wrapping_add(2_i64)) != 0_i64) { 440 } else { 443 });
        }
        _ => None,
    }
}

// split-helper 12/30 | addr=0x7bfb60 | source=crates/kr-app/src/play/mod.rs:2199 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7bfb60_part11(l: &mut Locals7BFB60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13130d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            return Some(441);
        }
        441 => {
            let _ = sub_13130d0(&[0_i64]);
            return Some(if ((0_i64.wrapping_add(2_i64)) != 0_i64) { 441 } else { 442 });
        }
        442 => {
            return Some(443);
        }
        443 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 444 } else { 445 });
        }
        444 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(445);
        }
        445 => {
            return Some(if ((0_i64.wrapping_add(3_i64)) != 0_i64) { 446 } else { 447 });
        }
        446 => {
            let _ = free(&[(0_i64.wrapping_add(0_i64))]);
            return Some(447);
        }
        447 => {
            return Some(if ((0_i64.wrapping_add(2_i64)) != 0_i64) { 448 } else { 449 });
        }
        448 => {
            let _ = free(&[(0_i64.wrapping_add(3_i64))]);
            return Some(449);
        }
        449 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 8_i64);
            l.v95 = ((l.v7.wrapping_add(16_i64)) as u64);
            l.v96 = (l.v7.wrapping_add(32_i64));
            let _ = (((l.v454 as i64).wrapping_add(0_i64)), l.v7);
            return Some(if (((l.v95 as i64) == 0_i64) || (l.v96 == 0_i64)) { 450 } else { 453 });
        }
        450 => {
            l.v8 = 0_i64;
            let _ = (((l.v457 as i64).wrapping_add(0_i64)), 0_i64);
            return Some(451);
        }
        451 => {
            l.v141 = 0_i64;
            return Some(615);
        }
        452 => {
            return Some(453);
        }
        453 => {
            l.v97 = (l.v7.wrapping_add(24_i64));
            l.size = (8_i64 as u64);
            l.v98 = (0_i64 as u64);
            l.v447 = (l.v97 as u64);
            let _ = (((l.v451 as i64).wrapping_add(0_i64)), l.v97);
            l.v99 = ((l.v95 as i64) as u64);
            l.v445 = (l.v95 as i64);
            return Some(454);
        }
        454 => {
            return Some(455);
        }
        455 => {
            return Some(if true { 456 } else { 537 });
        }
        456 => {
            return Some(if ((l.v98 as i64) != 0_i64) { 457 } else { 462 });
        }
        457 => {
            l.v100 = ((l.v451 as i64).wrapping_add(0_i64));
            return Some(if (((l.v451 as i64).wrapping_add(0_i64)) < ((l.v98 as i64).wrapping_add(1418_i64))) { 458 } else { 460 });
        }
        458 => {
            return Some(482);
        }
        459 => {
            return Some(460);
        }
        460 => {
            return Some(486);
        }
        461 => {
            return Some(462);
        }
        462 => {
            l.v92 = (((l.v451 as i64).wrapping_add(0_i64)) as u64);
            return Some(if (((l.v451 as i64).wrapping_add(0_i64)) == 0_i64) { 463 } else { 465 });
        }
        463 => {
            l.v98 = ((l.v99 as i64) as u64);
            return Some(480);
        }
        464 => {
            return Some(465);
        }
        465 => {
            l.v98 = ((l.v99 as i64) as u64);
            return Some(if ((((l.v451 as i64).wrapping_add(0_i64)) & 7_i64) == 0_i64) { 466 } else { 474 });
        }
        466 => {
            l.v104 = ((l.v451 as i64).wrapping_add(0_i64));
            return Some(if (((l.v451 as i64).wrapping_add(0_i64)) < 0_i64) { 467 } else { 469 });
        }
        467 => {
            return Some(480);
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
            l.v98 = ((((((((((l.v98 as i64).wrapping_add(1424_i64)).wrapping_add(1424_i64)).wrapping_add(1424_i64)).wrapping_add(1424_i64)).wrapping_add(1424_i64)).wrapping_add(1424_i64)).wrapping_add(1424_i64)).wrapping_add(1424_i64)) as u64);
            l.v104 = (l.v104 as i64).wrapping_sub(8_i64);
            return Some(if (l.v104 != 0_i64) { 470 } else { 472 });
        }
        472 => {
            return Some(480);
        }
        473 => {
            return Some(474);
        }
        474 => {
            l.v103 = 0_i64;
            return Some(475);
        }
        475 => {
            l.v98 = (((l.v98 as i64).wrapping_add(1424_i64)) as u64);
            l.v103 = (l.v103 as i64).wrapping_add(1_i64) as i64;
            return Some(if ((((l.v451 as i64).wrapping_add(0_i64)) & 7_i64) != l.v103) { 475 } else { 476 });
        }
        476 => {
            l.v104 = (((l.v451 as i64).wrapping_add(0_i64)).wrapping_sub(l.v103));
            return Some(if (((l.v451 as i64).wrapping_add(0_i64)) >= 0_i64) { 477 } else { 479 });
        }
        477 => {
            return Some(471);
        }
        478 => {
            return Some(479);
        }
        479 => {
            return Some(480);
        }
        _ => None,
    }
}

// split-helper 13/30 | addr=0x7bfb60 | source=crates/kr-app/src/play/mod.rs:2199 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7bfb60_part12(l: &mut Locals7BFB60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            l.v99 = (0_i64 as u64);
            l.v100 = 0_i64;
            return Some(if (((l.v98 as i64).wrapping_add(1418_i64)) != 0_i64) { 481 } else { 484 });
        }
        481 => {
            return Some(482);
        }
        482 => {
            l.v101 = l.v100;
            l.v102 = ((l.v98 as i64) as u64);
            return Some(490);
        }
        483 => {
            return Some(484);
        }
        484 => {
            return Some(485);
        }
        485 => {
            return Some(486);
        }
        486 => {
            l.v102 = ((l.v98 as i64) as u64);
            return Some(if ((l.v98 as i64) == 0_i64) { 487 } else { 488 });
        }
        487 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(488);
        }
        488 => {
            l.v99 = (l.v99 as i64).wrapping_add(1_i64) as u64;
            l.v101 = ((l.v98 as i64).wrapping_add(1416_i64));
            l.v98 = ((l.v98 as i64) as u64);
            return Some(if (l.v101 >= ((l.v102 as i64).wrapping_add(1418_i64))) { 485 } else { 489 });
        }
        489 => {
            return Some(490);
        }
        490 => {
            return Some(if ((l.v99 as i64) != 0_i64) { 491 } else { 507 });
        }
        491 => {
            l.v105 = ((l.v102 as i64).wrapping_add(((8_i64.wrapping_mul(l.v101)).wrapping_add(1432_i64))));
            return Some(if (((l.v99 as i64) & 7_i64) != 0_i64) { 492 } else { 498 });
        }
        492 => {
            l.v91 = 0_i64;
            return Some(493);
        }
        493 => {
            l.v98 = (l.v105 as u64);
            l.v105 = (l.v105.wrapping_add(1424_i64));
            l.v91 = (l.v91.wrapping_add(1_i64));
            return Some(if (((l.v99 as i64) & 7_i64) != l.v91) { 493 } else { 494 });
        }
        494 => {
            l.v92 = (((l.v99 as i64).wrapping_sub(l.v91)) as u64);
            return Some(if ((l.v99 as i64) < 8_i64) { 495 } else { 497 });
        }
        495 => {
            return Some(500);
        }
        496 => {
            return Some(497);
        }
        497 => {
            return Some(503);
        }
        498 => {
            l.v92 = ((l.v99 as i64) as u64);
            return Some(if ((l.v99 as i64) < 8_i64) { 499 } else { 502 });
        }
        499 => {
            return Some(500);
        }
        500 => {
            let _ = (((l.v451 as i64).wrapping_add(0_i64)), 0_i64);
            return Some(508);
        }
        501 => {
            return Some(502);
        }
        502 => {
            return Some(503);
        }
        503 => {
            return Some(504);
        }
        504 => {
            l.v98 = ((((((((l.v105.wrapping_add(1424_i64)).wrapping_add(1424_i64)).wrapping_add(1424_i64)).wrapping_add(1424_i64)).wrapping_add(1424_i64)).wrapping_add(1424_i64)).wrapping_add(1424_i64)) as u64);
            l.v105 = ((l.v98 as i64).wrapping_add(1424_i64));
            l.v92 = ((l.v92 as i64).wrapping_sub(8_i64) as u64);
            return Some(if ((l.v92 as i64) != 0_i64) { 504 } else { 505 });
        }
        505 => {
            return Some(500);
        }
        506 => {
            return Some(507);
        }
        507 => {
            let _ = (((l.v451 as i64).wrapping_add(0_i64)), (l.v101.wrapping_add(1_i64)));
            l.v98 = ((l.v102 as i64) as u64);
            return Some(508);
        }
        508 => {
            l.v106 = (104_i64.wrapping_mul(l.v101));
            l.s1a = ((l.v102 as i64).wrapping_add((l.v106.wrapping_add(280_i64))));
            let _ = (((l.v457 as i64).wrapping_add(0_i64)), l.v106);
            l.v442 = (((l.v102 as i64).wrapping_add((l.v106.wrapping_add(288_i64)))) as u64);
            return Some(if ((l.v442 as i64) == 7_i64) { 509 } else { 511 });
        }
        509 => {
            return Some(537);
        }
        510 => {
            return Some(511);
        }
        511 => {
            return Some(if (((l.v442 as i64) != 15_i64) || (bcmp(&[l.s1a, 0_i64, 15_i64]) != 0_i64)) { 512 } else { 532 });
        }
        512 => {
            l.v448 = l.v96;
            let _ = ((l.v452 as i64), (l.v447 as i64));
            return Some(513);
        }
        513 => {
            return Some(if true { 514 } else { 531 });
        }
        514 => {
            l.v108 = (((l.v95 as i64).wrapping_add(8_i64)) as u64);
            l.v446 = ((l.v95 as i64) as u64);
            let _ = ((l.v453 as i64), ((l.v95 as i64).wrapping_add(1418_i64)));
            l.v109 = (3_i64.wrapping_mul((8_i64.wrapping_mul((l.v453 as i64)))));
            l.v110 = -1_i64;
            return Some(515);
        }
        515 => {
            return Some(if (l.v109 == 0_i64) { 516 } else { 518 });
        }
        516 => {
            l.v110 = (l.v453 as i64);
            return Some(527);
        }
        517 => {
            return Some(518);
        }
        518 => {
            l.v111 = (((l.v108 as i64).wrapping_add(24_i64)) as u64);
            l.v112 = (((l.v108 as i64).wrapping_add(16_i64)) as u64);
            l.v113 = ((l.v442 as i64).wrapping_sub((l.v112 as i64)));
            return Some(if ((l.v442 as i64) < (l.v112 as i64)) { 519 } else { 520 });
        }
        519 => {
            l.v112 = ((l.v442 as i64) as u64);
            return Some(520);
        }
        _ => None,
    }
}

// split-helper 14/30 | addr=0x7bfb60 | source=crates/kr-app/src/play/mod.rs:2199 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7bfb60_part13(l: &mut Locals7BFB60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            l.v114 = (memcmp(&[l.s1a, ((l.v108 as i64).wrapping_add(8_i64)), (l.v112 as i64)]) as i32);
            return Some(if ((l.v114 as i64) != 0_i64) { 521 } else { 522 });
        }
        521 => {
            l.v113 = (l.v114 as i64);
            return Some(522);
        }
        522 => {
            l.v115 = (((if (l.v113 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v113 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v110 = (l.v110 as i64).wrapping_add(1_i64) as i64;
            l.v109 = (l.v109 as i64).wrapping_sub(24_i64);
            l.v108 = ((l.v111 as i64) as u64);
            return Some(if ((l.v115 as i64) == 1_i64) { 515 } else { 523 });
        }
        523 => {
            return Some(if ((l.v115 as i64) == 0_i64) { 524 } else { 526 });
        }
        524 => {
            return Some(575);
        }
        525 => {
            return Some(526);
        }
        526 => {
            return Some(527);
        }
        527 => {
            return Some(if ((l.v452 as i64) == 0_i64) { 528 } else { 530 });
        }
        528 => {
            return Some(560);
        }
        529 => {
            return Some(530);
        }
        530 => {
            let _ = ((l.v452 as i64), ((l.v452 as i64).wrapping_sub(1_i64)));
            l.v95 = (((l.v446 as i64).wrapping_add(((8_i64.wrapping_mul(l.v110)).wrapping_add(1424_i64)))) as u64);
            return Some(513);
        }
        531 => {
            return Some(532);
        }
        532 => {
            return Some(533);
        }
        533 => {
            l.v10 = l.a1;
            l.v99 = (0_i64 as u64);
            return Some(if (((l.v96.wrapping_neg()).wrapping_neg()) == 0_i64) { 534 } else { 536 });
        }
        534 => {
            return Some(582);
        }
        535 => {
            return Some(536);
        }
        536 => {
            return Some(455);
        }
        537 => {
            return Some(if (bcmp(&[l.s1a, 0_i64, 7_i64]) == 0_i64) { 538 } else { 540 });
        }
        538 => {
            return Some(533);
        }
        539 => {
            return Some(540);
        }
        540 => {
            l.v448 = l.v96;
            let _ = ((l.v452 as i64), (l.v447 as i64));
            return Some(541);
        }
        541 => {
            return Some(if true { 542 } else { 559 });
        }
        542 => {
            l.v116 = (((l.v95 as i64).wrapping_add(8_i64)) as u64);
            l.v446 = ((l.v95 as i64) as u64);
            let _ = ((l.v453 as i64), ((l.v95 as i64).wrapping_add(1418_i64)));
            l.v117 = (3_i64.wrapping_mul((8_i64.wrapping_mul((l.v453 as i64)))));
            l.v118 = -1_i64;
            return Some(543);
        }
        543 => {
            return Some(if (l.v117 == 0_i64) { 544 } else { 546 });
        }
        544 => {
            l.v118 = (l.v453 as i64);
            return Some(555);
        }
        545 => {
            return Some(546);
        }
        546 => {
            l.v119 = (((l.v116 as i64).wrapping_add(24_i64)) as u64);
            l.v120 = (((l.v116 as i64).wrapping_add(16_i64)) as u64);
            l.v121 = (((l.v120 as i64).wrapping_sub(7_i64)) as u64);
            return Some(if ((l.v120 as i64) >= 7_i64) { 547 } else { 548 });
        }
        547 => {
            l.v120 = (7_i64 as u64);
            return Some(548);
        }
        548 => {
            l.v122 = ((l.v121 as i64).wrapping_neg());
            l.v123 = (memcmp(&[l.s1a, ((l.v116 as i64).wrapping_add(8_i64)), (l.v120 as i64)]) as i32);
            return Some(if ((l.v123 as i64) != 0_i64) { 549 } else { 550 });
        }
        549 => {
            l.v122 = (l.v123 as i64);
            return Some(550);
        }
        550 => {
            l.v124 = (((if (l.v122 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v122 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v118 = (l.v118 as i64).wrapping_add(1_i64) as i64;
            l.v117 = (l.v117 as i64).wrapping_sub(24_i64);
            l.v116 = ((l.v119 as i64) as u64);
            return Some(if ((l.v124 as i64) == 1_i64) { 543 } else { 551 });
        }
        551 => {
            return Some(if ((l.v124 as i64) == 0_i64) { 552 } else { 554 });
        }
        552 => {
            return Some(575);
        }
        553 => {
            return Some(554);
        }
        554 => {
            return Some(555);
        }
        555 => {
            return Some(if ((l.v452 as i64) == 0_i64) { 556 } else { 558 });
        }
        556 => {
            return Some(559);
        }
        557 => {
            return Some(558);
        }
        558 => {
            let _ = ((l.v452 as i64), ((l.v452 as i64).wrapping_sub(1_i64)));
            l.v95 = (((l.v446 as i64).wrapping_add(((8_i64.wrapping_mul(l.v118)).wrapping_add(1424_i64)))) as u64);
            return Some(541);
        }
        559 => {
            return Some(560);
        }
        _ => None,
    }
}

// split-helper 15/30 | addr=0x7bfb60 | source=crates/kr-app/src/play/mod.rs:2199 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7bfb60_part14(l: &mut Locals7BFB60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c9570 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f50fd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            l.v125 = (((l.v457 as i64).wrapping_add(0_i64)).wrapping_add(((l.v102 as i64).wrapping_add(272_i64))));
            l.v126 = (0_i64.wrapping_add(2_i64));
            l.v127 = ((l.size as i64) as u64);
            return Some(if ((0_i64.wrapping_add(2_i64)) != 0_i64) { 561 } else { 576 });
        }
        561 => {
            l.v128 = (24_i64.wrapping_mul((0_i64.wrapping_add(2_i64))));
            l.v127 = ((l.size as i64) as u64);
            l.v129 = 0_i64;
            return Some(562);
        }
        562 => {
            return Some(if true { 563 } else { 572 });
        }
        563 => {
            return Some(if (((l.v127 as i64).wrapping_add((l.v129.wrapping_add(8_i64)))) == (l.v442 as i64)) { 564 } else { 568 });
        }
        564 => {
            l.v14 = ((if (bcmp(&[((l.v127 as i64).wrapping_add(l.v129)), l.s1a, (l.v442 as i64)]) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v127 = ((l.size as i64) as u64);
            return Some(if ((l.v14 as i64) != 0_i64) { 565 } else { 567 });
        }
        565 => {
            return Some(572);
        }
        566 => {
            return Some(567);
        }
        567 => {
            return Some(568);
        }
        568 => {
            l.v129 = (l.v129 as i64).wrapping_add(24_i64);
            return Some(if (l.v128 == l.v129) { 569 } else { 571 });
        }
        569 => {
            return Some(577);
        }
        570 => {
            return Some(571);
        }
        571 => {
            return Some(562);
        }
        572 => {
            l.v107 = (l.size as i64);
            l.v130 = (((l.size as i64).wrapping_add((l.v129.wrapping_add(16_i64)))) as u64);
            return Some(if ((l.v125.wrapping_add(96_i64)) < (l.v130 as i64)) { 573 } else { 574 });
        }
        573 => {
            l.v130 = ((l.v125.wrapping_add(96_i64)) as u64);
            return Some(574);
        }
        574 => {
            let _ = (((l.size as i64).wrapping_add((l.v129.wrapping_add(16_i64)))), (l.v130 as i64));
            return Some(575);
        }
        575 => {
            l.v10 = l.a1;
            return Some(580);
        }
        576 => {
            return Some(577);
        }
        577 => {
            l.v131 = (l.v125.wrapping_add(96_i64));
            l.v10 = l.a1;
            return Some(if (l.v126 == (0_i64.wrapping_add(0_i64))) { 578 } else { 579 });
        }
        578 => {
            let _ = sub_1c9570(&[0_i64]);
            l.v127 = ((0_i64.wrapping_add(1_i64)) as u64);
            return Some(579);
        }
        579 => {
            l.v132 = ((l.v127 as i64) as u64);
            l.v133 = (3_i64.wrapping_mul(l.v126));
            let _ = (((l.v132 as i64).wrapping_add((8_i64.wrapping_mul(l.v133)))), l.s1a);
            l.v107 = (l.v442 as i64);
            let _ = (((l.v132 as i64).wrapping_add(((8_i64.wrapping_mul(l.v133)).wrapping_add(8_i64)))), (l.v442 as i64));
            l.size = ((l.v132 as i64) as u64);
            let _ = (((l.v132 as i64).wrapping_add(((8_i64.wrapping_mul(l.v133)).wrapping_add(16_i64)))), l.v131);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v126.wrapping_add(1_i64)));
            return Some(580);
        }
        580 => {
            l.v69 = l.v443;
            l.v95 = (l.v445 as u64);
            l.v99 = (0_i64 as u64);
            l.v96 = (l.v448.wrapping_sub(1_i64));
            return Some(if (l.v448 != (0_i64.wrapping_add(1_i64))) { 454 } else { 581 });
        }
        581 => {
            return Some(582);
        }
        582 => {
            l.v134 = (0_i64.wrapping_add(2_i64));
            l.v8 = (0_i64.wrapping_add(1_i64));
            l.v7 = ((l.v454 as i64).wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(2_i64)) < 0_i64) { 583 } else { 585 });
        }
        583 => {
            return Some(599);
        }
        584 => {
            return Some(585);
        }
        585 => {
            let _ = ((l.v453 as i64), (0_i64.wrapping_add(2_i64)));
            return Some(if ((0_i64.wrapping_add(2_i64)) >= 0_i64) { 586 } else { 588 });
        }
        586 => {
            let _ = sub_f50fd0(&[(0_i64.wrapping_add(1_i64)), (l.v453 as i64)]);
            let _ = (((l.v457 as i64).wrapping_add(0_i64)), (0_i64.wrapping_add(0_i64)));
            l.v7 = ((l.v454 as i64).wrapping_add(0_i64));
            return Some(603);
        }
        587 => {
            return Some(588);
        }
        588 => {
            l.v134 = (l.v453 as i64);
            l.v413 = ((0_i64.wrapping_add(1_i64)).wrapping_add((24_i64.wrapping_mul((l.v453 as i64)))));
            l.v91 = ((0_i64.wrapping_add(1_i64)).wrapping_add(24_i64));
            l.v414 = 24_i64;
            l.v107 = (0_i64.wrapping_add(1_i64));
            l.v10 = l.a1;
            l.v69 = l.v443;
            l.v7 = ((l.v454 as i64).wrapping_add(0_i64));
            return Some(589);
        }
        589 => {
            l.v92 = ((l.v107.wrapping_add(40_i64)) as u64);
            l.v310 = ((if ((l.v92 as i64) < (l.v107.wrapping_add(16_i64))) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v107 = l.v91;
            return Some(if ((l.v310 as i64) != 0_i64) { 590 } else { 597 });
        }
        590 => {
            let _ = (0_i64, l.v91);
            l.v417 = l.v414;
            return Some(591);
        }
        591 => {
            l.v418 = l.v417;
            let _ = (((l.v8.wrapping_add(1_i64)).wrapping_add(l.v417)), ((l.v8.wrapping_add(-1_i64)).wrapping_add(l.v417)));
            let _ = ((l.v8.wrapping_add(l.v417)), _mm_loadu_si128(&[(l.v8.wrapping_add((l.v417.wrapping_sub(24_i64))))]));
            return Some(if (l.v417 == 24_i64) { 592 } else { 594 });
        }
        592 => {
            l.v415 = ((l.v8.wrapping_add(1_i64)).wrapping_add(8_i64));
            l.v416 = l.v8;
            return Some(596);
        }
        593 => {
            return Some(594);
        }
        594 => {
            l.v417 = (l.v417 as i64).wrapping_sub(24_i64);
            return Some(if ((l.v92 as i64) < ((l.v8.wrapping_add(-2_i64)).wrapping_add(l.v418))) { 591 } else { 595 });
        }
        595 => {
            l.v415 = (l.v8.wrapping_add(l.v418));
            l.v416 = (l.v8.wrapping_add(l.v417));
            return Some(596);
        }
        596 => {
            let _ = (l.v416, _mm_load_si128(&[0_i64]));
            let _ = ((l.v415.wrapping_sub(1_i64)), (l.v92 as i64));
            return Some(597);
        }
        597 => {
            l.v91 = (l.v107.wrapping_add(24_i64));
            l.v414 = (l.v414 as i64).wrapping_add(24_i64);
            return Some(if ((l.v107.wrapping_add(24_i64)) != l.v413) { 589 } else { 598 });
        }
        598 => {
            return Some(599);
        }
        599 => {
            let _ = (((l.v457 as i64).wrapping_add(0_i64)), (0_i64.wrapping_add(0_i64)));
            return Some(if (l.v134 == 0_i64) { 600 } else { 602 });
        }
        _ => None,
    }
}

// split-helper 16/30 | addr=0x7bfb60 | source=crates/kr-app/src/play/mod.rs:2199 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7bfb60_part15(l: &mut Locals7BFB60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        600 => {
            return Some(451);
        }
        601 => {
            return Some(602);
        }
        602 => {
            let _ = ((l.v453 as i64), l.v134);
            return Some(603);
        }
        603 => {
            l.v135 = 0_i64;
            l.v136 = l.v8;
            return Some(604);
        }
        604 => {
            l.v135 = (l.v135 as i64).wrapping_add(1_i64) as i64;
            l.v137 = (l.v136.wrapping_add(1_i64));
            return Some(if (l.v137 < 0_i64) { 605 } else { 607 });
        }
        605 => {
            return Some(1180);
        }
        606 => {
            return Some(607);
        }
        607 => {
            return Some(if (l.v137 != 0_i64) { 608 } else { 612 });
        }
        608 => {
            l.v138 = (l.v136.wrapping_add(0_i64));
            l.v139 = malloc(&[(l.v136.wrapping_add(1_i64))]);
            return Some(if (l.v139 == 0_i64) { 609 } else { 611 });
        }
        609 => {
            return Some(993);
        }
        610 => {
            return Some(611);
        }
        611 => {
            l.v140 = l.v139;
            let _ = memcpy(&[l.v139, l.v138, l.v137]);
            l.v7 = ((l.v454 as i64).wrapping_add(0_i64));
            return Some(613);
        }
        612 => {
            l.v140 = 1_i64;
            return Some(613);
        }
        613 => {
            let _ = ((l.v136.wrapping_add(0_i64)), l.v137);
            let _ = ((l.v136.wrapping_add(1_i64)), l.v140);
            let _ = (((l.v136.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v137);
            l.v136 = (l.v136.wrapping_add(24_i64));
            return Some(if ((l.v453 as i64) != l.v135) { 604 } else { 614 });
        }
        614 => {
            l.v10 = l.a1;
            l.v69 = l.v443;
            l.v141 = (l.v453 as i64);
            return Some(615);
        }
        615 => {
            l.v142 = ((0_i64.wrapping_add(l.v10)) as u64);
            return Some(if ((l.v142 as i64) != 0_i64) { 616 } else { 763 });
        }
        616 => {
            l.v143 = ((l.v10.wrapping_add(69728_i64)) as u64);
            l.v144 = (24_i64.wrapping_mul(l.v141));
            let _ = ((l.v453 as i64), l.v141);
            l.s1b = (l.v142 as i64);
            let _ = ((l.v452 as i64), (l.v143 as i64));
            return Some(if (l.v141 != 0_i64) { 617 } else { 665 });
        }
        617 => {
            l.v145 = (l.v10.wrapping_add(60520_i64));
            let _ = (((l.v451 as i64).wrapping_add(0_i64)), (l.v10.wrapping_add(60528_i64)));
            l.v448 = (((((l.v448 as i64) >> 32) << 32) | (((l.v10.wrapping_add(60928_i64)) as u32) as i64)));
            l.v146 = (0_i64 as u64);
            return Some(618);
        }
        618 => {
            return Some(if true { 619 } else { 662 });
        }
        619 => {
            l.v446 = ((l.v146 as i64) as u64);
            l.v442 = (((l.v452 as i64).wrapping_add((32_i64.wrapping_mul((l.v146 as i64))))) as u64);
            l.v147 = ((l.v442 as i64).wrapping_add(8_i64));
            l.v148 = (((l.v442 as i64).wrapping_add(16_i64)) as u64);
            l.v149 = (0_i64 as u64);
            l.v150 = l.v144;
            return Some(620);
        }
        620 => {
            return Some(if true { 621 } else { 630 });
        }
        621 => {
            return Some(if (((l.v8.wrapping_add(1_i64)).wrapping_add(({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v149 as i64).wrapping_div(_d) } }))) == (l.v148 as i64)) { 622 } else { 626 });
        }
        622 => {
            l.v14 = ((if (bcmp(&[({ let _ = (l.v8.wrapping_add((({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v149 as i64).wrapping_div(_d) } }).wrapping_add(1_i64)))); ({ let _ = l.v147; (l.v148 as i64) }) })]) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v150 = l.v144;
            return Some(if ((l.v14 as i64) != 0_i64) { 623 } else { 625 });
        }
        623 => {
            return Some(630);
        }
        624 => {
            return Some(625);
        }
        625 => {
            return Some(626);
        }
        626 => {
            l.v149 = ((l.v149 as i64).wrapping_add(24_i64) as u64);
            return Some(if (l.v150 == (l.v149 as i64)) { 627 } else { 629 });
        }
        627 => {
            return Some(632);
        }
        628 => {
            return Some(629);
        }
        629 => {
            return Some(620);
        }
        630 => {
            l.v151 = ((l.v442 as i64).wrapping_add(24_i64));
            return Some(if (l.v151 == 4294967295_i64) { 631 } else { 634 });
        }
        631 => {
            return Some(632);
        }
        632 => {
            l.v10 = l.a1;
            l.v69 = l.v443;
            l.v142 = (l.s1b as u64);
            l.v153 = ((l.v446 as i64) as u64);
            return Some(664);
        }
        633 => {
            return Some(634);
        }
        634 => {
            l.v152 = ((l.v151 & 16777215_i64) as u64);
            l.v75 = (((l.v451 as i64).wrapping_add(0_i64)) as u64);
            l.v10 = l.a1;
            l.v142 = (l.s1b as u64);
            l.v153 = ((l.v446 as i64) as u64);
            return Some(if (((l.v451 as i64).wrapping_add(0_i64)) <= (l.v152 as i64)) { 635 } else { 637 });
        }
        635 => {
            return Some(662);
        }
        636 => {
            return Some(637);
        }
        637 => {
            l.v154 = (2184_i64.wrapping_mul((l.v152 as i64)));
            return Some(if (((l.v145.wrapping_add((l.v154.wrapping_add(2170_i64)))) != 1_i64) || ((l.v145.wrapping_add((l.v154.wrapping_add(2175_i64)))) != ((((((l.v442 as i64).wrapping_add(24_i64)) as u64) >> 8) as u8) as i64))) { 638 } else { 640 });
        }
        638 => {
            return Some(662);
        }
        639 => {
            return Some(640);
        }
        _ => None,
    }
}

// split-helper 17/30 | addr=0x7bfb60 | source=crates/kr-app/src/play/mod.rs:2199 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7bfb60_part16(l: &mut Locals7BFB60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_114c0d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        640 => {
            return Some(641);
        }
        641 => {
            return Some(if (l.v151 != l.v448) { 642 } else { 658 });
        }
        642 => {
            l.v79 = ((l.v151 & 16777215_i64) as u64);
            return Some(if (((l.v451 as i64).wrapping_add(0_i64)) <= (l.v79 as i64)) { 643 } else { 645 });
        }
        643 => {
            return Some(1132);
        }
        644 => {
            return Some(645);
        }
        645 => {
            l.v155 = (2184_i64.wrapping_mul((l.v79 as i64)));
            l.v156 = (l.v145.wrapping_add(((2184_i64.wrapping_mul((l.v79 as i64))).wrapping_add(2136_i64))));
            return Some(if (l.v156 != 4294967295_i64) { 646 } else { 656 });
        }
        646 => {
            l.v157 = ((l.v156 & 16777215_i64) as u64);
            return Some(if ((((l.v451 as i64).wrapping_add(0_i64)) > (l.v157 as i64)) && ((l.v145.wrapping_add(((2184_i64.wrapping_mul((l.v157 as i64))).wrapping_add(2170_i64)))) == 1_i64)) { 647 } else { 655 });
        }
        647 => {
            l.v158 = (l.v145.wrapping_add((2184_i64.wrapping_mul((l.v157 as i64)))));
            return Some(if ((l.v158.wrapping_add(2175_i64)) == ((((l.v156 as u64) >> 24) as u8) as i64)) { 648 } else { 654 });
        }
        648 => {
            l.v159 = ((l.v145.wrapping_add((l.v155.wrapping_add(2160_i64)))) as u64);
            return Some(if ((l.v158.wrapping_add(1728_i64)) > (l.v159 as i64)) { 649 } else { 653 });
        }
        649 => {
            l.v14 = ((if (((l.v158.wrapping_add(1720_i64)).wrapping_add((4_i64.wrapping_mul((l.v159 as i64))))) == l.v151) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v151 = (((((l.v151 as i64) >> 32) << 32) | ((l.v156 as u32) as i64)));
            return Some(if ((l.v14 as i64) != 0_i64) { 650 } else { 652 });
        }
        650 => {
            return Some(641);
        }
        651 => {
            return Some(652);
        }
        652 => {
            return Some(653);
        }
        653 => {
            return Some(654);
        }
        654 => {
            return Some(655);
        }
        655 => {
            return Some(656);
        }
        656 => {
            return Some(663);
        }
        657 => {
            return Some(641);
        }
        658 => {
            l.v146 = (((l.v446 as i64).wrapping_add(1_i64)) as u64);
            return Some(if (((l.v446 as i64).wrapping_add(1_i64)) == l.s1b) { 659 } else { 661 });
        }
        659 => {
            l.v10 = l.a1;
            l.v7 = ((l.v454 as i64).wrapping_add(0_i64));
            l.v160 = l.v144;
            l.v161 = (l.s1b as u64);
            return Some(762);
        }
        660 => {
            return Some(661);
        }
        661 => {
            return Some(618);
        }
        662 => {
            return Some(663);
        }
        663 => {
            l.v69 = l.v443;
            return Some(664);
        }
        664 => {
            l.v143 = ((l.v442 as i64) as u64);
            return Some(666);
        }
        665 => {
            l.v153 = (0_i64 as u64);
            return Some(666);
        }
        666 => {
            l.v162 = ((l.v143 as i64) as u64);
            l.v163 = ((l.v143 as i64).wrapping_add(24_i64));
            return Some(if ((l.v163 != 4294967295_i64) && (({ let _ = ({ l.v164 = ((l.v163 & 16777215_i64) as u64); (l.v164 as i64) }); ((l.v10.wrapping_add(60528_i64)) > (l.v164 as i64)) }) && (({ let _ = ({ l.v165 = (l.v10.wrapping_add(60520_i64)); (l.v165 as i64) }); ({ let _ = ({ l.v166 = (2184_i64.wrapping_mul((l.v164 as i64))); (l.v166 as i64) }); ((l.v165.wrapping_add((l.v166.wrapping_add(2170_i64)))) == 1_i64) }) }) && ((l.v166.wrapping_add((l.v165.wrapping_add(2175_i64)))) == ((((((l.v143 as i64).wrapping_add(24_i64)) as u64) >> 8) as u8) as i64))))) { 667 } else { 671 });
        }
        667 => {
            l.v419 = l.v69;
            l.v420 = ((l.v153 as i64) as u64);
            let _ = sub_114c0d0(&[l.v419]);
            l.v153 = ((l.v420 as i64) as u64);
            return Some(if ((l.v162 as i64) != 0_i64) { 668 } else { 670 });
        }
        668 => {
            return Some(669);
        }
        669 => {
            l.v167 = ((l.v153 as i64) as u64);
            let _ = free(&[((l.v162 as i64).wrapping_add(8_i64))]);
            l.v153 = ((l.v167 as i64) as u64);
            return Some(670);
        }
        670 => {
            return Some(675);
        }
        671 => {
            return Some(if ((l.v143 as i64) != 0_i64) { 672 } else { 674 });
        }
        672 => {
            return Some(669);
        }
        673 => {
            return Some(674);
        }
        674 => {
            return Some(675);
        }
        675 => {
            l.v446 = ((l.v153 as i64) as u64);
            l.v168 = (((l.v153 as i64).wrapping_add(1_i64)) as u64);
            l.v169 = (l.v452 as i64);
            return Some(if (((l.v153 as i64).wrapping_add(1_i64)) < (l.v142 as i64)) { 676 } else { 760 });
        }
        676 => {
            return Some(if ((l.v453 as i64) != 0_i64) { 677 } else { 749 });
        }
        677 => {
            return Some(678);
        }
        678 => {
            return Some(if true { 679 } else { 740 });
        }
        679 => {
            l.v442 = ((l.v169.wrapping_add((32_i64.wrapping_mul((l.v168 as i64))))) as u64);
            l.v179 = ((l.v442 as i64).wrapping_add(8_i64));
            l.v180 = (((l.v442 as i64).wrapping_add(16_i64)) as u64);
            l.v181 = (0_i64 as u64);
            l.v182 = l.v144;
            return Some(680);
        }
        _ => None,
    }
}

// split-helper 18/30 | addr=0x7bfb60 | source=crates/kr-app/src/play/mod.rs:2199 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7bfb60_part17(l: &mut Locals7BFB60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        680 => {
            return Some(if true { 681 } else { 693 });
        }
        681 => {
            return Some(if (((l.v8.wrapping_add(1_i64)).wrapping_add(({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v181 as i64).wrapping_div(_d) } }))) == (l.v180 as i64)) { 682 } else { 686 });
        }
        682 => {
            l.v14 = ((if (bcmp(&[({ let _ = (l.v8.wrapping_add((({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v181 as i64).wrapping_div(_d) } }).wrapping_add(1_i64)))); ({ let _ = l.v179; (l.v180 as i64) }) })]) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v182 = l.v144;
            return Some(if ((l.v14 as i64) != 0_i64) { 683 } else { 685 });
        }
        683 => {
            return Some(693);
        }
        684 => {
            return Some(685);
        }
        685 => {
            return Some(686);
        }
        686 => {
            l.v181 = ((l.v181 as i64).wrapping_add(24_i64) as u64);
            return Some(if (l.v182 == (l.v181 as i64)) { 687 } else { 692 });
        }
        687 => {
            l.v183 = ((l.v442 as i64).wrapping_add(24_i64));
            l.v10 = l.a1;
            l.v184 = l.s1b;
            l.v169 = (l.v452 as i64);
            return Some(if (l.v183 == 4294967295_i64) { 688 } else { 690 });
        }
        688 => {
            return Some(733);
        }
        689 => {
            return Some(690);
        }
        690 => {
            l.v185 = ((l.v183 & 16777215_i64) as u64);
            l.v186 = ((l.a1.wrapping_add(60528_i64)) as u64);
            return Some(741);
        }
        691 => {
            return Some(692);
        }
        692 => {
            return Some(680);
        }
        693 => {
            l.v183 = ((l.v442 as i64).wrapping_add(24_i64));
            l.v10 = l.a1;
            l.v184 = l.s1b;
            l.v169 = (l.v452 as i64);
            return Some(if (l.v183 == 4294967295_i64) { 694 } else { 696 });
        }
        694 => {
            return Some(733);
        }
        695 => {
            return Some(696);
        }
        696 => {
            l.v185 = ((l.v183 & 16777215_i64) as u64);
            l.v186 = ((l.a1.wrapping_add(60528_i64)) as u64);
            return Some(if ((l.v186 as i64) <= (l.v185 as i64)) { 697 } else { 699 });
        }
        697 => {
            return Some(740);
        }
        698 => {
            return Some(699);
        }
        699 => {
            l.v187 = (l.a1.wrapping_add(60520_i64));
            return Some(if (((l.v187.wrapping_add(((2184_i64.wrapping_mul((l.v185 as i64))).wrapping_add(2170_i64)))) != 1_i64) || ((l.v187.wrapping_add(((2184_i64.wrapping_mul((l.v185 as i64))).wrapping_add(2175_i64)))) != ((((((l.v442 as i64).wrapping_add(24_i64)) as u64) >> 8) as u8) as i64))) { 700 } else { 702 });
        }
        700 => {
            return Some(740);
        }
        701 => {
            return Some(702);
        }
        702 => {
            l.v188 = (((l.v442 as i64).wrapping_add(24_i64)) as i32);
            return Some(703);
        }
        703 => {
            return Some(if true { 704 } else { 729 });
        }
        704 => {
            return Some(if ((l.v188 as i64) == (l.a1.wrapping_add(60928_i64))) { 705 } else { 707 });
        }
        705 => {
            l.v176 = ((l.v446 as i64) as u64);
            l.v177 = (32_i64.wrapping_mul((l.v446 as i64)));
            l.v178 = (_mm_loadu_si128(&[(l.v442 as i64)]) as i128);
            let _ = (((l.v452 as i64).wrapping_add((l.v177.wrapping_add(16_i64)))), _mm_loadu_si128(&[((l.v442 as i64).wrapping_add(16_i64))]));
            let _ = ((l.v169.wrapping_add(l.v177)), (l.v178 as i64));
            l.v446 = (((l.v176 as i64).wrapping_add(1_i64)) as u64);
            return Some(736);
        }
        706 => {
            return Some(707);
        }
        707 => {
            l.v189 = (((l.v188 as i64) & 16777215_i64) as u64);
            return Some(if ((l.v186 as i64) <= (l.v189 as i64)) { 708 } else { 710 });
        }
        708 => {
            return Some(994);
        }
        709 => {
            return Some(710);
        }
        710 => {
            l.v190 = (2184_i64.wrapping_mul((l.v189 as i64)));
            l.v191 = (l.v187.wrapping_add(((2184_i64.wrapping_mul((l.v189 as i64))).wrapping_add(2136_i64))));
            return Some(if (l.v191 == 4294967295_i64) { 711 } else { 713 });
        }
        711 => {
            return Some(741);
        }
        712 => {
            return Some(713);
        }
        713 => {
            l.v192 = ((l.v191 & 16777215_i64) as u64);
            return Some(if ((l.v186 as i64) <= (l.v192 as i64)) { 714 } else { 716 });
        }
        714 => {
            return Some(741);
        }
        715 => {
            return Some(716);
        }
        716 => {
            l.v193 = (2184_i64.wrapping_mul((l.v192 as i64)));
            return Some(if ((l.v187.wrapping_add((l.v193.wrapping_add(2170_i64)))) != 1_i64) { 717 } else { 719 });
        }
        717 => {
            return Some(741);
        }
        718 => {
            return Some(719);
        }
        719 => {
            l.v194 = (l.v187.wrapping_add(l.v193));
            return Some(if ((l.v194.wrapping_add(2175_i64)) != ((((l.v191 as u64) >> 24) as u8) as i64)) { 720 } else { 722 });
        }
        _ => None,
    }
}

// split-helper 19/30 | addr=0x7bfb60 | source=crates/kr-app/src/play/mod.rs:2199 | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7bfb60_part18(l: &mut Locals7BFB60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_114c0d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        720 => {
            return Some(729);
        }
        721 => {
            return Some(722);
        }
        722 => {
            l.v195 = ((l.v187.wrapping_add((l.v190.wrapping_add(2160_i64)))) as u64);
            l.v184 = l.s1b;
            return Some(if ((l.v194.wrapping_add(1728_i64)) > (l.v195 as i64)) { 723 } else { 727 });
        }
        723 => {
            l.v14 = ((if (((l.v194.wrapping_add(1720_i64)).wrapping_add((4_i64.wrapping_mul((l.v195 as i64))))) == (l.v188 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v188 = (l.v191 as i32);
            return Some(if ((l.v14 as i64) != 0_i64) { 724 } else { 726 });
        }
        724 => {
            return Some(703);
        }
        725 => {
            return Some(726);
        }
        726 => {
            return Some(727);
        }
        727 => {
            return Some(741);
        }
        728 => {
            return Some(703);
        }
        729 => {
            l.v184 = l.s1b;
            return Some(if ((l.v186 as i64) > (l.v185 as i64)) { 730 } else { 732 });
        }
        730 => {
            return Some(745);
        }
        731 => {
            return Some(732);
        }
        732 => {
            return Some(733);
        }
        733 => {
            return Some(if ((l.v442 as i64) != 0_i64) { 734 } else { 735 });
        }
        734 => {
            let _ = free(&[((l.v442 as i64).wrapping_add(8_i64))]);
            return Some(735);
        }
        735 => {
            return Some(736);
        }
        736 => {
            return Some(if (0_i64 == l.v184) { 737 } else { 739 });
        }
        737 => {
            return Some(761);
        }
        738 => {
            return Some(739);
        }
        739 => {
            return Some(678);
        }
        740 => {
            return Some(741);
        }
        741 => {
            return Some(if ((l.v186 as i64) <= (l.v185 as i64)) { 742 } else { 744 });
        }
        742 => {
            return Some(733);
        }
        743 => {
            return Some(744);
        }
        744 => {
            return Some(745);
        }
        745 => {
            l.v196 = (l.v10.wrapping_add(60520_i64));
            l.v197 = (2184_i64.wrapping_mul((l.v185 as i64)));
            return Some(if (((l.v196.wrapping_add((l.v197.wrapping_add(2170_i64)))) == 1_i64) && ((l.v197.wrapping_add((l.v196.wrapping_add(2175_i64)))) == ((((l.v183 as u64) >> 24) as u8) as i64))) { 746 } else { 747 });
        }
        746 => {
            let _ = sub_114c0d0(&[l.v443]);
            return Some(747);
        }
        747 => {
            return Some(733);
        }
        748 => {
            return Some(749);
        }
        749 => {
            l.v170 = (((l.v142 as i64).wrapping_sub(1_i64)) as u64);
            l.v171 = ((32_i64.wrapping_mul((l.v446 as i64))).wrapping_add(((l.v452 as i64).wrapping_add(56_i64))));
            return Some(750);
        }
        750 => {
            l.v172 = l.v171;
            return Some(if (l.v172 != 4294967295_i64) { 751 } else { 756 });
        }
        751 => {
            l.v173 = ((l.v172 & 16777215_i64) as u64);
            return Some(if ((l.v10.wrapping_add(60528_i64)) > (l.v173 as i64)) { 752 } else { 755 });
        }
        752 => {
            l.v174 = (l.v10.wrapping_add(60520_i64));
            l.v175 = (2184_i64.wrapping_mul((l.v173 as i64)));
            return Some(if (((l.v174.wrapping_add((l.v175.wrapping_add(2170_i64)))) == 1_i64) && ((l.v175.wrapping_add((l.v174.wrapping_add(2175_i64)))) == ((((l.v171 as u64) >> 8) as u8) as i64))) { 753 } else { 754 });
        }
        753 => {
            let _ = sub_114c0d0(&[l.v443]);
            return Some(754);
        }
        754 => {
            return Some(755);
        }
        755 => {
            return Some(756);
        }
        756 => {
            return Some(if ((l.v171.wrapping_sub(3_i64)) != 0_i64) { 757 } else { 758 });
        }
        757 => {
            let _ = free(&[(l.v171.wrapping_sub(2_i64))]);
            return Some(758);
        }
        758 => {
            l.v171 = (l.v171 as i64).wrapping_add(8_i64);
            l.v170 = (l.v170 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v446 as i64) != (l.v170 as i64)) { 750 } else { 759 });
        }
        759 => {
            return Some(760);
        }
        _ => None,
    }
}

// split-helper 20/30 | addr=0x7bfb60 | source=crates/kr-app/src/play/mod.rs:2199 | blocks=760..800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7bfb60_part19(l: &mut Locals7BFB60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_10c1e20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_114b970 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_114eb00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_116dcd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_118aa30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_130e130 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13130d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18d1d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_702340 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        760 => {
            return Some(761);
        }
        761 => {
            l.v161 = ((l.v446 as i64) as u64);
            let _ = ((0_i64.wrapping_add(l.v10)), (l.v446 as i64));
            l.v7 = ((l.v454 as i64).wrapping_add(0_i64));
            l.v160 = l.v144;
            return Some(762);
        }
        762 => {
            l.v141 = (l.v453 as i64);
            return Some(764);
        }
        763 => {
            l.v160 = (24_i64.wrapping_mul(l.v141));
            l.v161 = (0_i64 as u64);
            return Some(764);
        }
        764 => {
            l.v198 = (l.v8.wrapping_add(l.v160));
            l.v199 = l.v8;
            return Some(if (l.v141 == 0_i64) { 765 } else { 767 });
        }
        765 => {
            return Some(817);
        }
        766 => {
            return Some(767);
        }
        767 => {
            let _ = ((l.v453 as i64), (l.v10.wrapping_add(60512_i64)));
            l.v445 = (l.v10.wrapping_add(69720_i64));
            l.v199 = l.v8;
            l.v446 = (l.v198 as u64);
            return Some(768);
        }
        768 => {
            return Some(if (2_i64 != 0_i64) { 769 } else { 816 });
        }
        769 => {
            l.v200 = l.v199;
            l.v199 = (l.v199.wrapping_add(24_i64));
            return Some(if (l.v200 != -1_i64) { 770 } else { 814 });
        }
        770 => {
            l.v442 = (l.v200 as u64);
            l.v201 = (l.v200.wrapping_add(1_i64));
            l.v7 = (l.v200.wrapping_add(2_i64));
            let _ = ((l.v452 as i64), (l.v10.wrapping_add(69728_i64)));
            l.s1c = (l.v161 as i64);
            return Some(if ((l.v161 as i64) != 0_i64) { 771 } else { 779 });
        }
        771 => {
            l.v202 = (32_i64.wrapping_mul((l.v161 as i64)));
            l.v203 = (l.v452 as i64);
            return Some(772);
        }
        772 => {
            return Some(if (((l.v203.wrapping_add(16_i64)) != l.v7) || (bcmp(&[(l.v203.wrapping_add(8_i64)), l.v201, l.v7]) != 0_i64)) { 773 } else { 777 });
        }
        773 => {
            l.v203 = (l.v203 as i64).wrapping_add(32_i64);
            l.v202 = (l.v202 as i64).wrapping_sub(32_i64);
            return Some(if (l.v202 == 0_i64) { 774 } else { 776 });
        }
        774 => {
            return Some(780);
        }
        775 => {
            return Some(776);
        }
        776 => {
            return Some(772);
        }
        777 => {
            l.v204 = (l.v203.wrapping_add(24_i64));
            l.v10 = l.a1;
            l.v161 = (l.s1c as u64);
            return Some(790);
        }
        778 => {
            return Some(779);
        }
        779 => {
            return Some(780);
        }
        780 => {
            return Some(if ((sub_10c1e20(&[l.v201, l.v7]) == 1_i64) && (sub_118aa30(&[(l.v453 as i64), (l.v205 as i64)]) == 1_i64)) { 781 } else { 808 });
        }
        781 => {
            let _ = (((l.v451 as i64).wrapping_add(0_i64)), (l.v206 as i64));
            l.v207 = (sub_114eb00(&[l.v443, 0_i64, 3_i64]) as u32);
            let _ = sub_116dcd0(&[l.v443, (l.v207 as i64), 0_i64, 5_i64, 0_i64, 73_i64]);
            l.v208 = ((l.v451 as i64).wrapping_add(0_i64));
            let _ = (((l.v451 as i64).wrapping_add(0_i64)), (l.v207 as i64));
            let _ = sub_114b970(&[l.v443, l.v208, (l.v207 as i64), 4294967295_i64]);
            l.v10 = l.a1;
            return Some(if (l.v7 != 0_i64) { 782 } else { 786 });
        }
        782 => {
            l.v214 = malloc(&[l.v7]);
            l.v215 = l.s1c;
            return Some(if (l.v214 == 0_i64) { 783 } else { 785 });
        }
        783 => {
            return Some(393);
        }
        784 => {
            return Some(785);
        }
        785 => {
            l.v448 = l.v214;
            let _ = memcpy(&[l.v214, l.v201, l.v7]);
            return Some(787);
        }
        786 => {
            l.v448 = (0_i64.wrapping_add(1_i64));
            l.v215 = l.s1c;
            return Some(787);
        }
        787 => {
            return Some(if (l.v215 == (l.a1.wrapping_add(69720_i64))) { 788 } else { 789 });
        }
        788 => {
            let _ = sub_18d1d0(&[l.v445, l.v211, l.v209, l.v210, l.v212, l.v213]);
            let _ = ((l.v452 as i64), (l.a1.wrapping_add(69728_i64)));
            return Some(789);
        }
        789 => {
            l.v216 = (32_i64.wrapping_mul(l.v215));
            l.v217 = (l.v452 as i64);
            let _ = (((l.v452 as i64).wrapping_add(l.v216)), l.v7);
            let _ = ((l.v217.wrapping_add((l.v216.wrapping_add(8_i64)))), l.v448);
            let _ = ((l.v217.wrapping_add((l.v216.wrapping_add(16_i64)))), l.v7);
            l.v204 = ((l.v451 as i64).wrapping_add(0_i64));
            let _ = ((l.v217.wrapping_add((l.v216.wrapping_add(24_i64)))), ((l.v451 as i64).wrapping_add(0_i64)));
            l.v161 = ((l.v215.wrapping_add(1_i64)) as u64);
            let _ = ((0_i64.wrapping_add(l.a1)), (l.v161 as i64));
            return Some(790);
        }
        790 => {
            let _ = (((l.v582 as i64).wrapping_add(1_i64)), l.v443);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 8_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 1_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), 1_i64);
            let _ = (((l.v582 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = sub_130e130(&[0_i64, l.v204]);
            l.v487 = ((l.v582 as i64) as i128);
            let _ = (0_i64, 0_i64);
            let _ = (0_i64, 0_i64);
            let _ = sub_702340(&[0_i64, ((l.v459 as i64).wrapping_add(0_i64)), l.v201, l.v7, (l.v509 as i64), 0_i64]);
            l.v218 = (_mm_load_si128(&[0_i64]) as i128);
            l.v219 = (_mm_load_si128(&[0_i64]) as i128);
            let _ = ((0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(2_i64)));
            l.v582 = (_mm_load_si128(&[(l.v487 as i64)]) as i128);
            let _ = ((0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (0_i64, (l.v219 as i64));
            let _ = (0_i64, (l.v218 as i64));
            return Some(if ((0_i64.wrapping_add(2_i64)) != 0_i64) { 791 } else { 794 });
        }
        791 => {
            return Some(792);
        }
        792 => {
            let _ = sub_13130d0(&[0_i64]);
            return Some(if ((0_i64.wrapping_add(2_i64)) != 0_i64) { 792 } else { 793 });
        }
        793 => {
            return Some(794);
        }
        794 => {
            l.v7 = ((l.v454 as i64).wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 795 } else { 796 });
        }
        795 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(796);
        }
        796 => {
            return Some(if ((0_i64.wrapping_add(3_i64)) != 0_i64) { 797 } else { 798 });
        }
        797 => {
            let _ = free(&[(0_i64.wrapping_add(0_i64))]);
            return Some(798);
        }
        798 => {
            return Some(if ((0_i64.wrapping_add(2_i64)) != 0_i64) { 799 } else { 800 });
        }
        799 => {
            let _ = free(&[(0_i64.wrapping_add(3_i64))]);
            return Some(800);
        }
        _ => None,
    }
}

// split-helper 21/30 | addr=0x7bfb60 | source=crates/kr-app/src/play/mod.rs:2199 | blocks=800..840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7bfb60_part20(l: &mut Locals7BFB60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_10c1e20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11750d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_118aa30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6360a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_736f40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        800 => {
            return Some(if ((l.v442 as i64) == ((0.0_f64).to_bits() as i64)) { 801 } else { 807 });
        }
        801 => {
            return Some(802);
        }
        802 => {
            l.v198 = (l.v446 as i64);
            return Some(if (l.v199 == (l.v446 as i64)) { 803 } else { 805 });
        }
        803 => {
            return Some(817);
        }
        804 => {
            return Some(805);
        }
        805 => {
            return Some(768);
        }
        806 => {
            return Some(807);
        }
        807 => {
            return Some(812);
        }
        808 => {
            l.v10 = l.a1;
            l.v7 = ((l.v454 as i64).wrapping_add(0_i64));
            l.v161 = (l.s1c as u64);
            return Some(if ((l.v442 as i64) == ((0.0_f64).to_bits() as i64)) { 809 } else { 811 });
        }
        809 => {
            return Some(802);
        }
        810 => {
            return Some(811);
        }
        811 => {
            return Some(812);
        }
        812 => {
            let _ = free(&[l.v201]);
            return Some(802);
        }
        813 => {
            return Some(814);
        }
        814 => {
            return Some(816);
        }
        815 => {
            return Some(768);
        }
        816 => {
            l.v198 = (l.v446 as i64);
            return Some(817);
        }
        817 => {
            return Some(if (l.v198 != l.v199) { 818 } else { 823 });
        }
        818 => {
            l.v220 = (({ let _d = 0_i64; if _d == 0 { 0_i64 } else { (l.v198.wrapping_sub(l.v199)).wrapping_div(_d) } }) as u64);
            l.v221 = (l.v199.wrapping_add(1_i64));
            return Some(819);
        }
        819 => {
            return Some(if ((l.v221.wrapping_sub(1_i64)) != 0_i64) { 820 } else { 821 });
        }
        820 => {
            return Some(821);
        }
        821 => {
            l.v221 = (l.v221 as i64).wrapping_add(3_i64);
            l.v220 = (l.v220 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v220 as i64) != 0_i64) { 819 } else { 822 });
        }
        822 => {
            return Some(823);
        }
        823 => {
            return Some(if (((l.v457 as i64).wrapping_add(0_i64)) != 0_i64) { 824 } else { 825 });
        }
        824 => {
            let _ = free(&[l.v8]);
            return Some(825);
        }
        825 => {
            l.v69 = l.v443;
            l.v71 = (l.v460 as i64);
            return Some(if ((l.v7.wrapping_add(89_i64)) == 1_i64) { 826 } else { 831 });
        }
        826 => {
            return Some(if ((sub_10c1e20(&[0_i64, 11_i64]) == 1_i64) && (sub_118aa30(&[(l.v10.wrapping_add(60512_i64)), (l.v222 as i64)]) == 1_i64)) { 827 } else { 828 });
        }
        827 => {
            let _ = sub_11750d0(&[l.v443, (l.v223 as i64), 0_i64, 7_i64, 0_i64, 4_i64, 0_i64]);
            return Some(828);
        }
        828 => {
            return Some(if ((sub_10c1e20(&[0_i64, 12_i64]) == 1_i64) && (sub_118aa30(&[(l.v10.wrapping_add(60512_i64)), (l.v224 as i64)]) == 1_i64)) { 829 } else { 830 });
        }
        829 => {
            let _ = sub_11750d0(&[l.v443, (l.v225 as i64), 0_i64, 7_i64, 0_i64, 4_i64, 0_i64]);
            return Some(830);
        }
        830 => {
            return Some(831);
        }
        831 => {
            return Some(832);
        }
        832 => {
            l.v14 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v14 as i64) != 0_i64) { 833 } else { 834 });
        }
        833 => {
            let _ = sub_6360a0(&[l.v71]);
            return Some(834);
        }
        834 => {
            return Some(835);
        }
        835 => {
            l.v14 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v14 as i64) != 0_i64) { 836 } else { 837 });
        }
        836 => {
            let _ = sub_736f40(&[l.v7]);
            return Some(837);
        }
        837 => {
            return Some(838);
        }
        838 => {
            let _ = sub_b68e70(&[l.v579, 0_i64, 16_i64]);
            l.v227 = (sub_b68380(&[l.v226]) as f64);
            l.v9 = l.v458;
            return Some(if (l.v69 == 2_i64) { 839 } else { 841 });
        }
        839 => {
            return Some(852);
        }
        _ => None,
    }
}

// split-helper 22/30 | addr=0x7bfb60 | source=crates/kr-app/src/play/mod.rs:2199 | blocks=840..880
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7bfb60_part21(l: &mut Locals7BFB60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_631c90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_642470 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_656280 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7c47e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7c7920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7c7c80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7c8240 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a343d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a37490 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b71920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        840 => {
            return Some(841);
        }
        841 => {
            return Some(if (((l.v10.wrapping_add(66200_i64)) != -1_i64) && (((l.v227 as i64).wrapping_sub((l.v10.wrapping_add(66192_i64)))) <= ((250.0_f64).to_bits() as i64))) { 842 } else { 844 });
        }
        842 => {
            return Some(855);
        }
        843 => {
            return Some(844);
        }
        844 => {
            let _ = ((l.v442 as i64), (l.v227 as i64));
            let _ = sub_b68e70(&[0_i64, 0_i64, 13_i64]);
            let _ = sub_7c47e0(&[(0_i64.wrapping_add(1_i64)), l.v10]);
            let _ = sub_b71920(&[0_i64]);
            l.v228 = (l.v10.wrapping_add(57440_i64));
            l.v229 = 0_i64;
            return Some(if (l.v228 != 2_i64) { 845 } else { 846 });
        }
        845 => {
            l.v229 = l.v443;
            return Some(846);
        }
        846 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v229);
            return Some(if ((l.v228 == 2_i64) || ((0_i64.wrapping_add(1_i64)) == -1_i64)) { 847 } else { 861 });
        }
        847 => {
            return Some(if ((0_i64.wrapping_add(1_i64)) != -1_i64) { 848 } else { 850 });
        }
        848 => {
            l.v240 = (0_i64.wrapping_add(1_i64));
            return Some(849);
        }
        849 => {
            let _ = sub_7c8240(&[l.v240]);
            return Some(850);
        }
        850 => {
            return Some(if (l.v443 == 2_i64) { 851 } else { 854 });
        }
        851 => {
            return Some(852);
        }
        852 => {
            let _ = sub_b71920(&[l.v579]);
            return Some(2);
        }
        853 => {
            return Some(854);
        }
        854 => {
            return Some(855);
        }
        855 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[(l.v10.wrapping_add(48_i64))]), 0_i64])]) != 65535_i64) { 856 } else { 859 });
        }
        856 => {
            l.v7 = (((((l.v7 as i64) >> 32) << 32) | ((l.v443 as u32) as i64)));
            l.v354 = l.v456;
            let _ = sub_642470(&[l.v443, l.v450, l.v456, l.a7, (l.v10.wrapping_add(48_i64))]);
            let _ = sub_b68e70(&[0_i64, 0_i64, 13_i64]);
            l.v355 = 0_i64;
            return Some(if ((0_i64.wrapping_add(l.v10)) != -1_i64) { 857 } else { 858 });
        }
        857 => {
            l.v355 = (0_i64.wrapping_add(l.v10));
            return Some(858);
        }
        858 => {
            let _ = sub_631c90(&[l.v443, l.v450, l.v354, l.a7, (l.v10.wrapping_add(82392_i64)), l.v355]);
            let _ = sub_b71920(&[0_i64]);
            return Some(859);
        }
        859 => {
            return Some(852);
        }
        860 => {
            return Some(861);
        }
        861 => {
            let _ = ((l.v452 as i64), l.v229);
            let _ = memcpy(&[0_i64, (0_i64.wrapping_add(1_i64)), 1096_i64]);
            let _ = (l.dest, 0_i64);
            let _ = ((l.dest.wrapping_add(16_i64)), 0_i64);
            l.v230 = (0_i64.wrapping_add(2_i64));
            return Some(if ((0_i64.wrapping_add(2_i64)) != 0_i64) { 862 } else { 865 });
        }
        862 => {
            l.v231 = (0_i64.wrapping_add(1_i64));
            let _ = sub_7c7920(&[l.v443, l.dest, 0_i64, 8_i64, (0_i64.wrapping_add(1_i64))]);
            return Some(if (l.v230 != 1_i64) { 863 } else { 864 });
        }
        863 => {
            let _ = sub_7c7920(&[l.v443, l.dest, 0_i64, 7_i64, (l.v231.wrapping_add(40_i64))]);
            return Some(864);
        }
        864 => {
            return Some(865);
        }
        865 => {
            let _ = sub_7c7920(&[l.v443, l.dest, 0_i64, 3_i64, l.v491]);
            let _ = sub_7c7920(&[l.v443, l.dest, 0_i64, 4_i64, l.v508]);
            let _ = sub_7c7920(&[l.v443, l.dest, 0_i64, 4_i64, l.v507]);
            let _ = sub_7c7920(&[l.v443, l.dest, 0_i64, 5_i64, l.v492]);
            let _ = sub_7c7920(&[l.v443, l.dest, 0_i64, 5_i64, l.v500]);
            let _ = sub_7c7920(&[l.v443, l.dest, 0_i64, 3_i64, l.v505]);
            let _ = sub_7c7920(&[l.v443, l.dest, 0_i64, 5_i64, l.v506]);
            let _ = sub_7c7920(&[l.v443, l.dest, 0_i64, 5_i64, l.v494]);
            let _ = sub_7c7920(&[l.v443, l.dest, 0_i64, 4_i64, l.v504]);
            let _ = sub_7c7920(&[l.v443, l.dest, 0_i64, 4_i64, l.v499]);
            let _ = sub_7c7920(&[l.v443, l.dest, 0_i64, 3_i64, l.v498]);
            l.src = (0_i64.wrapping_add(1_i64));
            l.v586 = (0_i64.wrapping_add(1_i64));
            l.v587 = ((0_i64.wrapping_add(1_i64)).wrapping_add((40_i64.wrapping_mul((0_i64.wrapping_add(2_i64))))));
            l.v588 = (0_i64.wrapping_add(0_i64));
            l.v589 = ((0_i64.wrapping_add(0_i64)).wrapping_add((40_i64.wrapping_mul((0_i64.wrapping_add(1_i64))))));
            l.v446 = (l.dest as u64);
            l.v453 = ((l.dest.wrapping_add(8_i64)) as i128);
            l.v590 = 1_i64;
            l.v591 = 0_i64;
            l.v592 = 11_i64;
            l.v593 = l.v491;
            l.v594 = l.v508;
            l.v595 = l.v507;
            l.v596 = l.v492;
            l.v597 = l.v500;
            l.v598 = l.v505;
            l.v599 = l.v506;
            l.v600 = l.v494;
            l.v601 = l.v504;
            l.v602 = l.v499;
            l.v603 = l.v498;
            return Some(if ((sub_7c7c80(&[l.src]) & 1_i64) != 0_i64) { 866 } else { 895 });
        }
        866 => {
            l.v233 = l.v232;
            l.v234 = malloc(&[32_i64]);
            return Some(if (l.v234 == 0_i64) { 867 } else { 869 });
        }
        867 => {
            return Some(1131);
        }
        868 => {
            return Some(869);
        }
        869 => {
            l.v235 = l.v234;
            let _ = (l.v234, l.v233);
            let _ = (((l.v455.wrapping_add(0_i64)).wrapping_add(0_i64)), 4_i64);
            let _ = (((l.v455.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v234);
            let _ = (((l.v455.wrapping_add(1_i64)).wrapping_add(0_i64)), 1_i64);
            let _ = memcpy(&[l.dest, l.src, 152_i64]);
            l.v236 = 1_i64;
            l.v237 = -8_i64;
            return Some(870);
        }
        870 => {
            return Some(if (sub_7c7c80(&[l.dest]) == 1_i64) { 871 } else { 874 });
        }
        871 => {
            return Some(if (l.v236 == ((l.v455.wrapping_add(0_i64)).wrapping_add(0_i64))) { 872 } else { 873 });
        }
        872 => {
            l.v239 = l.v238;
            let _ = sub_18ae00(&[l.v455, l.v236, 1_i64, 8_i64, 8_i64]);
            l.v238 = l.v239;
            l.v235 = ((l.v455.wrapping_add(0_i64)).wrapping_add(1_i64));
            return Some(873);
        }
        873 => {
            let _ = ((l.v235.wrapping_add((8_i64.wrapping_mul(0_i64)))), l.v238);
            let _ = (((l.v455.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v236);
            l.v237 = (l.v237 as i64).wrapping_sub(8_i64);
            return Some(870);
        }
        874 => {
            l.v243 = ((l.v455.wrapping_add(0_i64)).wrapping_add(1_i64));
            let _ = (((l.v451 as i64).wrapping_add(0_i64)), ((l.v455.wrapping_add(0_i64)).wrapping_add(0_i64)));
            l.v244 = (l.v237.wrapping_neg());
            l.s1d = (0_i64 as i32);
            l.v448 = ((l.v455.wrapping_add(0_i64)).wrapping_add(1_i64));
            return Some(875);
        }
        875 => {
            l.v247 = l.v243;
            return Some(if (0_i64 != 0_i64) { 876 } else { 877 });
        }
        876 => {
            l.src = 0_i64;
            let _ = (l.dest, l.src);
            let _ = sub_225270(&[0_i64, 1_i64, l.dest, 0_i64, 0_i64]);
            return Some(877);
        }
        877 => {
            let _ = sub_656280(&[l.dest, l.v247]);
            l.v248 = (l.dest.wrapping_add(8_i64));
            l.v249 = sub_a343d0(&[(l.dest.wrapping_add(8_i64)), (l.dest.wrapping_add(16_i64))]);
            return Some(if (l.v249 != 0_i64) { 878 } else { 883 });
        }
        878 => {
            return Some(if (_InterlockedDecrement64(&[l.v249]) == 0_i64) { 879 } else { 880 });
        }
        879 => {
            let _ = sub_a37490(&[l.v249]);
            return Some(880);
        }
        _ => None,
    }
}

// split-helper 23/30 | addr=0x7bfb60 | source=crates/kr-app/src/play/mod.rs:2199 | blocks=880..920
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7bfb60_part22(l: &mut Locals7BFB60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6635e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7c7f40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b71920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        880 => {
            return Some(if (l.dest != 0_i64) { 881 } else { 882 });
        }
        881 => {
            let _ = free(&[l.v248]);
            return Some(882);
        }
        882 => {
            return Some(886);
        }
        883 => {
            return Some(if (l.dest != 0_i64) { 884 } else { 885 });
        }
        884 => {
            let _ = free(&[l.v248]);
            return Some(885);
        }
        885 => {
            let _ = sub_b68e70(&[l.dest, 0_i64, 11_i64]);
            l.v245 = (sub_6635e0(&[l.v443, l.v247]) as i8);
            let _ = sub_b71920(&[l.dest]);
            l.v246 = ((l.s1d as i64) as i32);
            l.v246 = ((((((l.v246 as i64) >> 8) << 8) | ((((l.v245 as i64) | (l.s1d as i64)) as u8) as i64))) as i32);
            l.s1d = ((l.v246 as i64) as i32);
            return Some(886);
        }
        886 => {
            l.v243 = (l.v243 as i64).wrapping_add(1_i64) as i64;
            l.v244 = (l.v244 as i64).wrapping_sub(8_i64);
            return Some(if (l.v244 != 0_i64) { 875 } else { 887 });
        }
        887 => {
            return Some(if (((l.v451 as i64).wrapping_add(0_i64)) != 0_i64) { 888 } else { 889 });
        }
        888 => {
            let _ = free(&[l.v448]);
            return Some(889);
        }
        889 => {
            l.v10 = l.a1;
            l.v241 = (0_i64.wrapping_add(2_i64));
            return Some(if ((0_i64.wrapping_add(2_i64)) == 0_i64) { 890 } else { 894 });
        }
        890 => {
            return Some(891);
        }
        891 => {
            let _ = ((l.v467.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v467.wrapping_add(2_i64)), -1_i64);
            let _ = ((((l.v467.wrapping_add(0_i64)) as u8) as i64), 2_i64);
            return Some(892);
        }
        892 => {
            let _ = (((l.v455.wrapping_add(0_i64)).wrapping_add(1_i64)), 1_i64);
            let _ = (((l.v455.wrapping_add(1_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = (((l.v455.wrapping_add(0_i64)).wrapping_add(0_i64)), 2_i64);
            return Some(903);
        }
        893 => {
            return Some(894);
        }
        894 => {
            return Some(899);
        }
        895 => {
            l.s1d = ((((((l.s1d as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as i32);
            l.v10 = l.a1;
            l.v241 = (0_i64.wrapping_add(2_i64));
            return Some(if ((0_i64.wrapping_add(2_i64)) == 0_i64) { 896 } else { 898 });
        }
        896 => {
            return Some(891);
        }
        897 => {
            return Some(898);
        }
        898 => {
            return Some(899);
        }
        899 => {
            l.v242 = (0_i64.wrapping_add(1_i64));
            let _ = sub_7c7f40(&[l.v467, (0_i64.wrapping_add(1_i64))]);
            return Some(if (l.v241 == 1_i64) { 900 } else { 902 });
        }
        900 => {
            return Some(892);
        }
        901 => {
            return Some(902);
        }
        902 => {
            let _ = sub_7c7f40(&[l.v455, (l.v242.wrapping_add(40_i64))]);
            return Some(903);
        }
        903 => {
            let _ = sub_7c7f40(&[l.v470, l.v499]);
            let _ = sub_7c7f40(&[l.v471, l.v504]);
            let _ = sub_7c7f40(&[l.v472, l.v491]);
            let _ = sub_7c7f40(&[l.v473, l.v508]);
            let _ = sub_7c7f40(&[l.v474, l.v507]);
            let _ = sub_7c7f40(&[l.v475, l.v492]);
            let _ = sub_7c7f40(&[l.v476, l.v500]);
            let _ = sub_7c7f40(&[l.v477, l.v505]);
            let _ = sub_7c7f40(&[l.v478, l.v506]);
            let _ = sub_7c7f40(&[l.v479, l.v494]);
            let _ = sub_7c7f40(&[l.v480, l.v495]);
            let _ = sub_7c7f40(&[l.v481, l.v498]);
            let _ = sub_7c7f40(&[l.v482, l.v493]);
            let _ = sub_7c7f40(&[l.v483, l.v488]);
            let _ = sub_7c7f40(&[l.v484, l.v497]);
            let _ = qmemcpy(&[l.dest, l.v467, 32_i64]);
            l.v250 = (_mm_loadu_si128(&[(l.v455.wrapping_add(1_i64))]) as i128);
            let _ = ((l.dest.wrapping_add(32_i64)), (l.v455.wrapping_add(0_i64)));
            l.v469 = ((l.v250 as i64) as i128);
            l.v251 = (0_i64.wrapping_add(0_i64));
            l.v252 = (40_i64.wrapping_mul((0_i64.wrapping_add(1_i64))));
            l.v253 = ((0_i64.wrapping_add(0_i64)).wrapping_add((40_i64.wrapping_mul((0_i64.wrapping_add(1_i64))))));
            return Some(904);
        }
        904 => {
            return Some(if (l.v252 == 0_i64) { 905 } else { 907 });
        }
        905 => {
            l.v257 = 8_i64;
            l.v7 = 0_i64;
            l.v258 = 0_i64;
            return Some(946);
        }
        906 => {
            return Some(907);
        }
        907 => {
            l.v254 = ((l.v251 ^ -9223372036854775808_i64) as u64);
            l.v251 = (l.v251 as i64).wrapping_add(10_i64);
            return Some(if ((l.v254 as i64) == 4_i64) { 908 } else { 910 });
        }
        908 => {
            l.v256 = ((l.v251.wrapping_sub(4_i64)) as i128);
            return Some(918);
        }
        909 => {
            return Some(910);
        }
        910 => {
            return Some(if ((l.v254 as i64) == 3_i64) { 911 } else { 913 });
        }
        911 => {
            l.v256 = (0_i64 as i128);
            let _ = (((l.v256 as i64).wrapping_add(0_i64)), (l.v251.wrapping_sub(8_i64)));
            return Some(918);
        }
        912 => {
            return Some(913);
        }
        913 => {
            l.v252 = (l.v252 as i64).wrapping_sub(40_i64);
            return Some(if ((l.v254 as i64) != 2_i64) { 904 } else { 914 });
        }
        914 => {
            l.v255 = ((l.v251.wrapping_sub(3_i64)) as u64);
            return Some(if ((l.v251.wrapping_sub(32_i64)) != 0_i64) { 915 } else { 916 });
        }
        915 => {
            l.v256 = (0_i64 as i128);
            let _ = (((l.v256 as i64).wrapping_add(0_i64)), (l.v255 as i64));
            return Some(917);
        }
        916 => {
            l.v259 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v255 as i64), 0_i64]), 0_i64]) as i128);
            l.v256 = (_mm_unpackhi_pd(&[(l.v259 as i64), (l.v259 as i64)]) as i128);
            let _ = (((l.v256 as i64).wrapping_add(0_i64)), (((l.v256 as i64).wrapping_add(0_i64)).wrapping_add(((l.v259 as i64).wrapping_add(0_i64)))));
            return Some(917);
        }
        917 => {
            return Some(918);
        }
        918 => {
            l.v451 = ((l.v256 as i64) as i128);
            l.v260 = malloc(&[32_i64]);
            return Some(if (l.v260 == 0_i64) { 919 } else { 921 });
        }
        919 => {
            return Some(1131);
        }
        _ => None,
    }
}

// split-helper 24/30 | addr=0x7bfb60 | source=crates/kr-app/src/play/mod.rs:2199 | blocks=920..960
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7bfb60_part23(l: &mut Locals7BFB60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadh_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_65d0c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        920 => {
            return Some(921);
        }
        921 => {
            let _ = (l.v260, ((l.v451 as i64).wrapping_add(0_i64)));
            l.src = 0_i64;
            l.v586 = l.v260;
            l.v587 = 1_i64;
            l.v7 = 1_i64;
            l.v262 = (_mm_loadl_epi64(&[0_i64]) as i128);
            l.v263 = (0_i64 as i128);
            return Some(922);
        }
        922 => {
            return Some(if true { 923 } else { 945 });
        }
        923 => {
            return Some(if (l.v251 == l.v253) { 924 } else { 925 });
        }
        924 => {
            l.v251 = l.v253;
            l.v266 = 0_i64;
            return Some(939);
        }
        925 => {
            l.v264 = ((l.v251 ^ -9223372036854775808_i64) as u64);
            l.v251 = (l.v251 as i64).wrapping_add(10_i64);
            return Some(match (l.v264 as i64) {
                0_i64 => 927, /* unrecovered variant at 0x7bfb60 */
                _ => 936, /* unrecovered default arm at 0x7bfb60 */
            });
        }
        926 => {
            return Some(927);
        }
        927 => {
            l.v261 = ((l.v251.wrapping_sub(4_i64)) as i128);
            return Some(938);
        }
        928 => {
            return Some(929);
        }
        929 => {
            l.v261 = (0_i64 as i128);
            let _ = (((l.v261 as i64).wrapping_add(0_i64)), (l.v251.wrapping_sub(8_i64)));
            return Some(938);
        }
        930 => {
            return Some(931);
        }
        931 => {
            l.v265 = ((l.v251.wrapping_sub(3_i64)) as u64);
            return Some(if ((l.v251.wrapping_sub(32_i64)) != 0_i64) { 932 } else { 933 });
        }
        932 => {
            l.v261 = (0_i64 as i128);
            let _ = (((l.v261 as i64).wrapping_add(0_i64)), (l.v265 as i64));
            return Some(934);
        }
        933 => {
            l.v267 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v265 as i64), (l.v262 as i64)]), (l.v263 as i64)]) as i128);
            l.v261 = (_mm_unpackhi_pd(&[(l.v267 as i64), (l.v267 as i64)]) as i128);
            let _ = (((l.v261 as i64).wrapping_add(0_i64)), (((l.v261 as i64).wrapping_add(0_i64)).wrapping_add(((l.v267 as i64).wrapping_add(0_i64)))));
            return Some(934);
        }
        934 => {
            return Some(938);
        }
        935 => {
            return Some(936);
        }
        936 => {
            return Some(922);
        }
        937 => {
            return Some(938);
        }
        938 => {
            l.v266 = 1_i64;
            return Some(939);
        }
        939 => {
            return Some(if (l.v266 != 1_i64) { 940 } else { 942 });
        }
        940 => {
            return Some(945);
        }
        941 => {
            return Some(942);
        }
        942 => {
            return Some(if (l.v7 == l.src) { 943 } else { 944 });
        }
        943 => {
            l.v451 = ((l.v261 as i64) as i128);
            let _ = sub_18ae00(&[l.src, l.v7, 1_i64, 8_i64, 8_i64]);
            l.v261 = ((l.v451 as i64) as i128);
            l.v263 = (0_i64 as i128);
            l.v262 = (_mm_loadl_epi64(&[0_i64]) as i128);
            l.v260 = l.v586;
            return Some(944);
        }
        944 => {
            let _ = ((l.v260.wrapping_add(0_i64)), ((l.v261 as i64).wrapping_add(0_i64)));
            l.v587 = l.v7;
            return Some(922);
        }
        945 => {
            l.v258 = l.src;
            l.v257 = l.v586;
            return Some(946);
        }
        946 => {
            l.v268 = ((l.v501 ^ -9223372036854775808_i64) as u64);
            l.v269 = (l.v443 as u64);
            let _ = (((l.v451 as i64).wrapping_add(0_i64)), l.v257);
            l.v448 = l.v258;
            return Some(if ((l.v501 ^ -9223372036854775808_i64) == 4_i64) { 947 } else { 948 });
        }
        947 => {
            l.v457 = ((l.v502 as i64) as i128);
            return Some(958);
        }
        948 => {
            return Some(if ((l.v268 as i64) == 3_i64) { 949 } else { 950 });
        }
        949 => {
            l.v271 = ((l.v502 as i64) as i128);
            let _ = ((l.v271 as i64), (l.v502 as i64));
            l.v457 = ((l.v271 as i64) as i128);
            return Some(957);
        }
        950 => {
            return Some(if ((l.v268 as i64) == 2_i64) { 951 } else { 955 });
        }
        951 => {
            return Some(if ((l.v502 as i64) != 0_i64) { 952 } else { 953 });
        }
        952 => {
            l.v270 = (0_i64 as i128);
            let _ = ((l.v270 as i64), (l.v503 as i64));
            l.v457 = ((l.v270 as i64) as i128);
            return Some(954);
        }
        953 => {
            l.v272 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v503 as i64), 0_i64]), 0_i64]) as i128);
            l.v273 = (_mm_unpackhi_pd(&[(l.v272 as i64), (l.v272 as i64)]) as i128);
            let _ = (((l.v273 as i64).wrapping_add(0_i64)), (((l.v273 as i64).wrapping_add(0_i64)).wrapping_add(((l.v272 as i64).wrapping_add(0_i64)))));
            l.v457 = ((l.v273 as i64) as i128);
            return Some(954);
        }
        954 => {
            return Some(956);
        }
        955 => {
            l.v457 = (-4616189618054758400_i64 as i128);
            return Some(956);
        }
        956 => {
            return Some(957);
        }
        957 => {
            return Some(958);
        }
        958 => {
            let _ = ((l.v510.wrapping_add(16_i64)), -1_i64);
            let _ = ((l.v520.wrapping_add(0_i64)), 2_i64);
            l.v521 = 1_i64;
            l.v522 = -1_i64;
            l.v523 = (2_i64 as i8);
            l.v524 = 1_i64;
            l.v525 = -1_i64;
            l.v526 = (2_i64 as i8);
            l.v527 = 1_i64;
            l.v528 = -1_i64;
            l.v529 = (2_i64 as i8);
            l.v530 = 1_i64;
            l.v531 = -1_i64;
            l.v532 = (2_i64 as i8);
            l.v533 = 1_i64;
            l.v534 = -1_i64;
            l.v535 = (2_i64 as i8);
            l.v536 = 1_i64;
            l.v537 = -1_i64;
            l.v538 = (2_i64 as i8);
            l.v539 = 1_i64;
            l.v540 = -1_i64;
            l.v541 = (2_i64 as i8);
            l.v542 = 1_i64;
            l.v543 = -1_i64;
            l.v544 = (2_i64 as i8);
            l.v545 = 1_i64;
            l.v546 = -1_i64;
            l.v547 = (2_i64 as i8);
            l.v548 = 1_i64;
            l.v549 = -1_i64;
            l.v550 = (2_i64 as i8);
            l.v551 = 1_i64;
            l.v552 = -1_i64;
            l.v553 = (2_i64 as i8);
            l.v554 = 1_i64;
            l.v555 = -1_i64;
            l.v556 = (2_i64 as i8);
            l.v557 = 1_i64;
            l.v558 = -1_i64;
            l.v559 = (2_i64 as i8);
            l.v560 = 1_i64;
            l.v561 = -1_i64;
            l.v562 = (2_i64 as i8);
            l.v563 = 0_i64;
            l.v564 = 2_i64;
            l.v565 = (2_i64 as i8);
            l.v566 = (0_i64 as i128);
            l.v567 = (2_i64 as i8);
            l.v568 = 1_i64;
            l.v569 = -1_i64;
            let _ = memset(&[l.v574, 1_i64, 0_i64]);
            l.v509 = (((0.0_f64).to_bits() as i64) as f64);
            let _ = (l.v510, 8_i64);
            l.v570 = (_mm_loadh_ps(&[0_i64]) as i128);
            l.v578 = (0_i64 as i8);
            l.v575 = (0_i64 as i32);
            l.v576 = (1_i64 as i8);
            l.v573 = (1065353216_i64 as i32);
            l.v515 = (0_i64 as i32);
            l.v516 = (0_i64 as i32);
            l.v517 = ((((((l.v517 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as i128);
            l.v519 = (0_i64 as i32);
            l.v571 = 0_i64;
            l.v572 = 0_i64;
            l.v577 = (0_i64 as i32);
            l.v514 = -1_i64;
            let _ = memcpy(&[l.src, l.dest, 544_i64]);
            let _ = sub_65d0c0(&[l.v520]);
            let _ = (l.dest, 0_i64);
            let _ = ((l.dest.wrapping_add(32_i64)), 0_i64);
            let _ = ((l.v470.wrapping_add(0_i64)), 0_i64);
            return Some(959);
        }
        959 => {
            return Some(if true { 960 } else { 964 });
        }
        _ => None,
    }
}

// split-helper 25/30 | addr=0x7bfb60 | source=crates/kr-app/src/play/mod.rs:2199 | blocks=960..1000
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7bfb60_part24(l: &mut Locals7BFB60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_17772f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_594a30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f3650 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_631200 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        960 => {
            let _ = sub_17772f0(&[l.v455, l.dest]);
            return Some(if (((l.v455.wrapping_add(0_i64)).wrapping_add(0_i64)) == 0_i64) { 961 } else { 963 });
        }
        961 => {
            return Some(964);
        }
        962 => {
            return Some(963);
        }
        963 => {
            let _ = sub_594a30(&[l.v455]);
            return Some(959);
        }
        964 => {
            let _ = sub_631200(&[l.dest, l.v443, 0_i64, 162_i64]);
            l.v278 = l.dest;
            return Some(if (l.dest == -1_i64) { 965 } else { 967 });
        }
        965 => {
            return Some(980);
        }
        966 => {
            return Some(967);
        }
        967 => {
            l.v279 = (l.dest.wrapping_add(8_i64));
            let _ = (l.dest, (l.dest.wrapping_add(8_i64)));
            let _ = ((l.dest.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.dest.wrapping_add(32_i64)), l.dest);
            let _ = sub_5f3650(&[l.v455, l.dest]);
            return Some(if (((l.v455.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 968 } else { 1028 });
        }
        968 => {
            l.v291 = ((l.v455.wrapping_add(0_i64)).wrapping_add(1_i64));
            return Some(if (((l.v455.wrapping_add(0_i64)).wrapping_add(1_i64)) == 1_i64) { 969 } else { 973 });
        }
        969 => {
            l.v295 = ((((l.v455.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add(8_i64)) & 3_i64);
            return Some(if (((l.v295.wrapping_sub(2_i64)) < 2_i64) || (l.v295 == 0_i64)) { 970 } else { 972 });
        }
        970 => {
            return Some(978);
        }
        971 => {
            return Some(972);
        }
        972 => {
            l.v269 = (((l.v455.wrapping_add(0_i64)).wrapping_add(1_i64)) as u64);
            let _ = ((((l.v455.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add(8_i64)).wrapping_sub(1_i64));
            return Some(977);
        }
        973 => {
            return Some(if ((((l.v455.wrapping_add(0_i64)).wrapping_add(1_i64)) != 0_i64) || ((((l.v455.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add(16_i64)) == 0_i64)) { 974 } else { 976 });
        }
        974 => {
            return Some(978);
        }
        975 => {
            return Some(976);
        }
        976 => {
            l.v269 = (((l.v455.wrapping_add(0_i64)).wrapping_add(1_i64)) as u64);
            let _ = free(&[(((l.v455.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add(8_i64))]);
            return Some(977);
        }
        977 => {
            l.v291 = (l.v269 as i64);
            return Some(978);
        }
        978 => {
            let _ = free(&[l.v291]);
            l.v296 = (-1_i64 as u64);
            return Some(if (l.v278 != 0_i64) { 979 } else { 981 });
        }
        979 => {
            let _ = free(&[l.v279]);
            return Some(980);
        }
        980 => {
            l.v296 = (-1_i64 as u64);
            return Some(981);
        }
        981 => {
            return Some(982);
        }
        982 => {
            l.v334 = (l.v10.wrapping_add(42528_i64));
            l.v335 = ((l.v488 ^ -9223372036854775808_i64) as u64);
            l.v336 = ((l.v442 as i64) as f64);
            return Some(if ((l.v488 ^ -9223372036854775808_i64) == 4_i64) { 983 } else { 984 });
        }
        983 => {
            l.v337 = ((l.v489 as i64) as i128);
            return Some(1022);
        }
        984 => {
            return Some(if ((l.v335 as i64) == 3_i64) { 985 } else { 986 });
        }
        985 => {
            l.v337 = ((l.v489 as i64) as i128);
            let _ = (((l.v337 as i64).wrapping_add(0_i64)), (l.v489 as i64));
            return Some(1021);
        }
        986 => {
            return Some(if ((l.v335 as i64) != 2_i64) { 987 } else { 1017 });
        }
        987 => {
            l.v338 = (0_i64 as u64);
            return Some(988);
        }
        988 => {
            l.v137 = -1_i64;
            return Some(if ((l.v338 as i64) < (l.v334.wrapping_add(32_i64))) { 989 } else { 999 });
        }
        989 => {
            l.v341 = ((l.v334.wrapping_add(24_i64)).wrapping_add((736_i64.wrapping_mul((l.v338 as i64)))));
            l.v275 = ((l.v341.wrapping_add(368_i64)) as i128);
            l.v274 = (((0.0_f64).to_bits() as i64) as f64);
            let _ = (((l.v454 as i64).wrapping_add(0_i64)), (l.v275 as i64));
            return Some(if ((l.v275 as i64) != ((0.0_f64).to_bits() as i64)) { 990 } else { 998 });
        }
        990 => {
            l.v137 = (l.v341.wrapping_add(120_i64));
            return Some(if (l.v137 != 0_i64) { 991 } else { 996 });
        }
        991 => {
            let _ = ((l.v460 as i64), (l.v296 as i64));
            l.v342 = (l.v341.wrapping_add(112_i64));
            l.v343 = malloc(&[l.v137]);
            return Some(if (l.v343 == 0_i64) { 992 } else { 995 });
        }
        992 => {
            return Some(993);
        }
        993 => {
            let _ = sub_16c973(&[1_i64, l.v137]);
            return Some(994);
        }
        994 => {
            let _ = sub_172658(&[(l.v189 as i64), (l.v186 as i64), 0_i64]);
            return Some(995);
        }
        995 => {
            l.v335 = (l.v343 as u64);
            let _ = memcpy(&[l.v343, l.v342, l.v137]);
            l.v336 = ((l.v442 as i64) as f64);
            l.v296 = ((l.v460 as i64) as u64);
            return Some(997);
        }
        996 => {
            l.v335 = (1_i64 as u64);
            return Some(997);
        }
        997 => {
            l.v275 = ((l.v341.wrapping_add(376_i64)) as i128);
            l.v276 = ((l.v341.wrapping_add(392_i64)) as i128);
            l.v277 = ((l.v341.wrapping_add(408_i64)) as i128);
            return Some(998);
        }
        998 => {
            l.v10 = l.a1;
            return Some(999);
        }
        999 => {
            return Some(if (((l.v452 as i64).wrapping_add(8760_i64)) != -1_i64) { 1000 } else { 1001 });
        }
        _ => None,
    }
}

// split-helper 26/30 | addr=0x7bfb60 | source=crates/kr-app/src/play/mod.rs:2199 | blocks=1000..1040
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7bfb60_part25(l: &mut Locals7BFB60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_65fd90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d1eece = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1000 => {
            l.v344 = ((l.v452 as i64).wrapping_add(8760_i64));
            l.v345 = ((l.v296 as i64) as u64);
            l.v452 = ((l.v275 as i64) as i128);
            l.v460 = ((l.v276 as i64) as i128);
            l.v466 = ((l.v277 as i64) as i128);
            let _ = sub_65fd90(&[l.v344, (l.v274 as i64), (l.v275 as i64), (l.v276 as i64), (l.v336 as i64)]);
            l.v277 = ((l.v466 as i64) as i128);
            l.v276 = ((l.v460 as i64) as i128);
            l.v275 = ((l.v452 as i64) as i128);
            l.v296 = ((l.v345 as i64) as u64);
            l.v336 = ((l.v442 as i64) as f64);
            return Some(1001);
        }
        1001 => {
            let _ = ((l.v10.wrapping_add(66192_i64)), (l.v336 as i64));
            let _ = ((l.v10.wrapping_add(66200_i64)), l.v448);
            let _ = ((0_i64.wrapping_add(l.v10)), ((l.v451 as i64).wrapping_add(0_i64)));
            let _ = ((l.v10.wrapping_add(66216_i64)), l.v7);
            let _ = ((l.v10.wrapping_add(66224_i64)), l.v137);
            let _ = ((0_i64.wrapping_add(l.v10)), (l.v335 as i64));
            let _ = ((l.v10.wrapping_add(66240_i64)), l.v137);
            let _ = ((l.v10.wrapping_add(66248_i64)), ((l.v454 as i64).wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(l.v10)), (l.v275 as i64));
            let _ = ((l.v10.wrapping_add(66272_i64)), (l.v276 as i64));
            let _ = ((l.v10.wrapping_add(66288_i64)), (l.v277 as i64));
            let _ = ((0_i64.wrapping_add(l.v10)), (l.v296 as i64));
            let _ = ((l.v10.wrapping_add(66312_i64)), 1_i64);
            let _ = ((l.v10.wrapping_add(66320_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(l.v10)), (l.v447 as i64));
            let _ = ((l.v10.wrapping_add(66336_i64)), ((l.v459 as i64).wrapping_add(0_i64)));
            let _ = ((l.v10.wrapping_add(66344_i64)), l.v445);
            let _ = ((0_i64.wrapping_add(l.v10)), (l.v269 as i64));
            let _ = ((l.v10.wrapping_add(66360_i64)), l.v461);
            let _ = ((l.v10.wrapping_add(66368_i64)), l.v462);
            let _ = ((0_i64.wrapping_add(l.v10)), (l.size as i64));
            let _ = ((l.v10.wrapping_add(66384_i64)), l.v465);
            let _ = ((l.v10.wrapping_add(66392_i64)), (l.v464 as i64));
            let _ = ((0_i64.wrapping_add(l.v10)), 0_i64);
            let _ = ((l.v10.wrapping_add(66408_i64)), 0_i64);
            l.v346 = ((l.v517 as i64) as i128);
            let _ = ((l.v10.wrapping_add(66432_i64)), _mm_loadu_si128(&[(l.v518 as i64)]));
            let _ = ((l.v10.wrapping_add(66416_i64)), (l.v346 as i64));
            let _ = ((0_i64.wrapping_add(l.v10)), 0_i64);
            let _ = memcpy(&[(l.v10.wrapping_add(66456_i64)), l.src, 544_i64]);
            let _ = ((0_i64.wrapping_add(l.v10)), 0_i64);
            let _ = ((l.v10.wrapping_add(67008_i64)), ((l.v457 as i64).wrapping_add(0_i64)));
            let _ = ((l.v10.wrapping_add(67016_i64)), (l.v446 as i64));
            let _ = ((0_i64.wrapping_add(l.v10)), (l.v453 as i64));
            let _ = ((l.v10.wrapping_add(67040_i64)), 1065353216_i64);
            let _ = ((l.v10.wrapping_add(67044_i64)), 72340172838076673_i64);
            let _ = ((l.v10.wrapping_add(67052_i64)), 72057594054770945_i64);
            let _ = ((l.v10.wrapping_add(67060_i64)), 0_i64);
            let _ = ((l.v10.wrapping_add(67064_i64)), 0_i64);
            let _ = ((l.v10.wrapping_add(67066_i64)), 2_i64);
            l.v9 = l.v458;
            return Some(if (((l.v10.wrapping_add(70260_i64)) & ((l.s1d as i64) & 1_i64)) != 0_i64) { 1002 } else { 1015 });
        }
        1002 => {
            l.v347 = (0_i64.wrapping_add(l.v10));
            return Some(if ((l.v347.wrapping_add(16_i64)) != 0_i64) { 1003 } else { 1004 });
        }
        1003 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(1004);
        }
        1004 => {
            l.v348 = (0_i64.wrapping_add(l.v10));
            let _ = ((l.v347.wrapping_add(16_i64)), -1_i64);
            l.v349 = ((l.v347.wrapping_add(32_i64)).wrapping_sub(2880_i64));
            l.v350 = ((l.v347.wrapping_add(112_i64)) as f64);
            l.v351 = (2880_i64.wrapping_mul((l.v347.wrapping_add(40_i64))));
            l.v352 = 0_i64;
            return Some(1005);
        }
        1005 => {
            return Some(if (l.v351 != 0_i64) { 1006 } else { 1014 });
        }
        1006 => {
            l.v353 = (l.v349.wrapping_add(2880_i64));
            l.v351 = (l.v351 as i64).wrapping_sub(2880_i64);
            l.v14 = ((if ((l.v349.wrapping_add(5736_i64)) == l.v348) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v349 = (l.v349 as i64).wrapping_add(2880_i64);
            return Some(if ((l.v14 as i64) != 0_i64) { 1007 } else { 1013 });
        }
        1007 => {
            return Some(if ((l.v353.wrapping_add(336_i64)) != -1_i64) { 1008 } else { 1011 });
        }
        1008 => {
            return Some(if ((l.v353.wrapping_add(512_i64)) != -1_i64) { 1009 } else { 1010 });
        }
        1009 => {
            l.s1g = (l.v347.wrapping_add(112_i64));
            let _ = sub_d1eece(&[(l.v353.wrapping_add(512_i64)), l.v351, l.v349, l.v348]);
            l.v350 = (l.s1g as f64);
            return Some(1010);
        }
        1010 => {
            let _ = ((l.v353.wrapping_add(512_i64)), -1_i64);
            return Some(1011);
        }
        1011 => {
            let _ = ((l.v353.wrapping_add(2848_i64)), ((l.v350 as i64).wrapping_add(((3000.0_f64).to_bits() as i64))));
            l.v352 = ((l.v347.wrapping_add(16_i64)).wrapping_add(1_i64));
            return Some(1014);
        }
        1012 => {
            return Some(1013);
        }
        1013 => {
            return Some(1005);
        }
        1014 => {
            let _ = ((l.v347.wrapping_add(16_i64)), l.v352);
            return Some(1015);
        }
        1015 => {
            l.v240 = 0_i64;
            return Some(849);
        }
        1016 => {
            return Some(1017);
        }
        1017 => {
            return Some(if ((l.v489 as i64) != 0_i64) { 1018 } else { 1019 });
        }
        1018 => {
            l.v337 = (0_i64 as i128);
            let _ = (((l.v337 as i64).wrapping_add(0_i64)), (l.v490 as i64));
            return Some(1020);
        }
        1019 => {
            l.v339 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(l.v490 as i64), 0_i64]), 0_i64]) as i128);
            l.v337 = (_mm_unpackhi_pd(&[(l.v339 as i64), (l.v339 as i64)]) as i128);
            let _ = (((l.v337 as i64).wrapping_add(0_i64)), (((l.v337 as i64).wrapping_add(0_i64)).wrapping_add(((l.v339 as i64).wrapping_add(0_i64)))));
            return Some(1020);
        }
        1020 => {
            return Some(1021);
        }
        1021 => {
            return Some(1022);
        }
        1022 => {
            l.v275 = (0_i64 as i128);
            l.v274 = (fmax(&[((l.v337 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64)]) as f64);
            let _ = (((l.v276 as i64).wrapping_add(1_i64)), ((l.v337 as i64).wrapping_add(1_i64)));
            let _ = ((l.v276 as i64), ((l.v274 as i64).wrapping_sub(((9.223372036854776e18_f64).to_bits() as i64))));
            l.v340 = (0_i64 as u64);
            return Some(if ((l.v274 as i64) >= ((0.0_f64).to_bits() as i64)) { 1023 } else { 1024 });
        }
        1023 => {
            l.v340 = ((l.v274 as i64) as u64);
            return Some(1024);
        }
        1024 => {
            l.v338 = (-1_i64 as u64);
            return Some(if ((l.v274 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 1025 } else { 1026 });
        }
        1025 => {
            l.v338 = ((l.v340 as i64) as u64);
            return Some(1026);
        }
        1026 => {
            return Some(988);
        }
        1027 => {
            return Some(1028);
        }
        1028 => {
            let _ = qmemcpy(&[l.dest, l.v455, 32_i64]);
            return Some(if (l.v278 != 0_i64) { 1029 } else { 1030 });
        }
        1029 => {
            let _ = free(&[l.v279]);
            return Some(1030);
        }
        1030 => {
            return Some(if ((l.dest.wrapping_add(0_i64)) != 5_i64) { 1031 } else { 1033 });
        }
        1031 => {
            let _ = (((l.v459 as i64).wrapping_add(0_i64)), 1_i64);
            l.v269 = (-1_i64 as u64);
            l.v290 = 0_i64;
            l.v447 = (0_i64 as u64);
            return Some(1147);
        }
        1032 => {
            return Some(1033);
        }
        1033 => {
            return Some(if ((l.dest.wrapping_add(8_i64)) == 0_i64) { 1034 } else { 1036 });
        }
        1034 => {
            return Some(1120);
        }
        1035 => {
            return Some(1036);
        }
        1036 => {
            l.v447 = ((l.dest.wrapping_add(16_i64)) as u64);
            let _ = (((l.v454 as i64).wrapping_add(0_i64)), (l.dest.wrapping_add(8_i64)));
            l.v280 = (l.dest.wrapping_add(8_i64));
            return Some(1037);
        }
        1037 => {
            return Some(if (2_i64 != 0_i64) { 1038 } else { 1077 });
        }
        1038 => {
            l.v281 = (l.v280.wrapping_add(360_i64));
            l.v445 = l.v280;
            l.size = ((l.v280.wrapping_add(626_i64)) as u64);
            l.v282 = (3_i64.wrapping_mul((8_i64.wrapping_mul((l.size as i64)))));
            l.v283 = (-1_i64 as u64);
            return Some(1039);
        }
        1039 => {
            return Some(if (l.v282 == 0_i64) { 1040 } else { 1042 });
        }
        _ => None,
    }
}

// split-helper 27/30 | addr=0x7bfb60 | source=crates/kr-app/src/play/mod.rs:2199 | blocks=1040..1080
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7bfb60_part26(l: &mut Locals7BFB60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a07480 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1040 => {
            l.v283 = ((l.size as i64) as u64);
            return Some(1072);
        }
        1041 => {
            return Some(1042);
        }
        1042 => {
            l.v284 = (l.v281.wrapping_add(24_i64));
            l.v285 = ((l.v281.wrapping_add(16_i64)) as u64);
            l.v286 = (((l.v285 as i64).wrapping_sub(2_i64)) as u64);
            return Some(if ((l.v285 as i64) >= 2_i64) { 1043 } else { 1044 });
        }
        1043 => {
            l.v285 = (2_i64 as u64);
            return Some(1044);
        }
        1044 => {
            l.v287 = ((l.v286 as i64).wrapping_neg());
            l.v288 = (memcmp(&[0_i64, (l.v281.wrapping_add(8_i64)), (l.v285 as i64)]) as i32);
            return Some(if ((l.v288 as i64) != 0_i64) { 1045 } else { 1046 });
        }
        1045 => {
            l.v287 = (l.v288 as i64);
            return Some(1046);
        }
        1046 => {
            l.v289 = (((if (l.v287 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v287 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v283 = (l.v283 as i64).wrapping_add(1_i64) as u64;
            l.v282 = (l.v282 as i64).wrapping_sub(24_i64);
            l.v281 = l.v284;
            return Some(if ((l.v289 as i64) == 1_i64) { 1039 } else { 1047 });
        }
        1047 => {
            return Some(if ((l.v289 as i64) == 0_i64) { 1048 } else { 1071 });
        }
        1048 => {
            l.v290 = (l.v445.wrapping_add((32_i64.wrapping_mul((l.v283 as i64)))));
            l.v10 = l.a1;
            return Some(if (l.v290 == 3_i64) { 1049 } else { 1059 });
        }
        1049 => {
            l.v292 = (l.v290.wrapping_add(24_i64));
            return Some(if (l.v292 < 0_i64) { 1050 } else { 1052 });
        }
        1050 => {
            return Some(1180);
        }
        1051 => {
            return Some(1052);
        }
        1052 => {
            return Some(if (l.v292 != 0_i64) { 1053 } else { 1057 });
        }
        1053 => {
            l.v8 = (l.v290.wrapping_add(24_i64));
            l.v293 = (l.v290.wrapping_add(16_i64));
            l.v294 = malloc(&[l.v8]);
            return Some(if (l.v294 == 0_i64) { 1054 } else { 1056 });
        }
        1054 => {
            return Some(1130);
        }
        1055 => {
            return Some(1056);
        }
        1056 => {
            let _ = (((l.v459 as i64).wrapping_add(0_i64)), l.v294);
            let _ = memcpy(&[l.v294, l.v293, l.v8]);
            l.v290 = l.v8;
            l.v447 = (l.v8 as u64);
            return Some(1058);
        }
        1057 => {
            let _ = (((l.v459 as i64).wrapping_add(0_i64)), 1_i64);
            l.v290 = 0_i64;
            l.v447 = (0_i64 as u64);
            return Some(1058);
        }
        1058 => {
            return Some(1069);
        }
        1059 => {
            return Some(if (l.v290 == 2_i64) { 1060 } else { 1067 });
        }
        1060 => {
            l.v297 = (l.v290.wrapping_add(8_i64));
            return Some(if (l.v297 != 0_i64) { 1061 } else { 1065 });
        }
        1061 => {
            return Some(if (l.v297 == 1_i64) { 1062 } else { 1063 });
        }
        1062 => {
            l.v298 = ((l.v290.wrapping_add(16_i64)) as f64);
            return Some(1064);
        }
        1063 => {
            l.v298 = ((l.v290.wrapping_add(16_i64)) as f64);
            return Some(1064);
        }
        1064 => {
            return Some(1066);
        }
        1065 => {
            l.v299 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v290.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v298 = (((_mm_unpackhi_pd(&[(l.v299 as i64), (l.v299 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v299 as i64).wrapping_add(0_i64)))) as f64);
            return Some(1066);
        }
        1066 => {
            let _ = (((l.v455.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v455.wrapping_add(0_i64)).wrapping_add(1_i64)), 1_i64);
            let _ = (((l.v455.wrapping_add(1_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = sub_a07480(&[l.v455, (l.v298 as i64)]);
            let _ = (((l.v459 as i64).wrapping_add(0_i64)), ((l.v455.wrapping_add(0_i64)).wrapping_add(1_i64)));
            l.v447 = (((l.v455.wrapping_add(0_i64)).wrapping_add(0_i64)) as u64);
            l.v290 = ((l.v455.wrapping_add(1_i64)).wrapping_add(0_i64));
            return Some(1068);
        }
        1067 => {
            l.v447 = (-1_i64 as u64);
            return Some(1068);
        }
        1068 => {
            return Some(1069);
        }
        1069 => {
            return Some(1078);
        }
        1070 => {
            return Some(1071);
        }
        1071 => {
            return Some(1072);
        }
        1072 => {
            l.v290 = ((l.v447 as i64).wrapping_sub(1_i64));
            return Some(if ((l.v447 as i64) != 0_i64) { 1073 } else { 1075 });
        }
        1073 => {
            l.v447 = (l.v447 as i64).wrapping_sub(1_i64) as u64;
            l.v280 = (l.v445.wrapping_add(((8_i64.wrapping_mul((l.v283 as i64))).wrapping_add(632_i64))));
            return Some(1037);
        }
        1074 => {
            return Some(1075);
        }
        1075 => {
            return Some(1077);
        }
        1076 => {
            return Some(1037);
        }
        1077 => {
            l.v447 = (-1_i64 as u64);
            l.v10 = l.a1;
            return Some(1078);
        }
        1078 => {
            l.v300 = ((l.v454 as i64).wrapping_add(0_i64));
            return Some(if (((l.v454 as i64).wrapping_add(0_i64)) == 0_i64) { 1079 } else { 1086 });
        }
        1079 => {
            return Some(1080);
        }
        _ => None,
    }
}

// split-helper 28/30 | addr=0x7bfb60 | source=crates/kr-app/src/play/mod.rs:2199 | blocks=1080..1120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7bfb60_part27(l: &mut Locals7BFB60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a07480 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1080 => {
            return Some(if ((l.v447 as i64) == -1_i64) { 1081 } else { 1083 });
        }
        1081 => {
            return Some(1120);
        }
        1082 => {
            return Some(1083);
        }
        1083 => {
            return Some(1084);
        }
        1084 => {
            l.v269 = (-1_i64 as u64);
            return Some(1145);
        }
        1085 => {
            return Some(1086);
        }
        1086 => {
            l.v445 = l.v290;
            let _ = ((l.v460 as i64), (l.dest.wrapping_add(16_i64)));
            return Some(1087);
        }
        1087 => {
            l.v301 = (l.v300.wrapping_add(360_i64));
            let _ = (((l.v454 as i64).wrapping_add(0_i64)), l.v300);
            l.size = ((l.v300.wrapping_add(626_i64)) as u64);
            l.v302 = (3_i64.wrapping_mul((8_i64.wrapping_mul((l.size as i64)))));
            l.v303 = (-1_i64 as u64);
            return Some(1088);
        }
        1088 => {
            return Some(if (l.v302 == 0_i64) { 1089 } else { 1095 });
        }
        1089 => {
            l.v303 = ((l.size as i64) as u64);
            return Some(1090);
        }
        1090 => {
            l.v10 = l.a1;
            l.v310 = ((if ((l.v460 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = ((l.v460 as i64), ((l.v460 as i64).wrapping_sub(1_i64)));
            l.v290 = l.v445;
            return Some(if ((l.v310 as i64) != 0_i64) { 1091 } else { 1093 });
        }
        1091 => {
            return Some(1080);
        }
        1092 => {
            return Some(1093);
        }
        1093 => {
            l.v300 = (((l.v454 as i64).wrapping_add(0_i64)).wrapping_add(((8_i64.wrapping_mul((l.v303 as i64))).wrapping_add(632_i64))));
            return Some(1087);
        }
        1094 => {
            return Some(1095);
        }
        1095 => {
            l.v304 = (l.v301.wrapping_add(24_i64));
            l.v305 = ((l.v301.wrapping_add(16_i64)) as u64);
            l.v306 = (((l.v305 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v305 as i64) >= 4_i64) { 1096 } else { 1097 });
        }
        1096 => {
            l.v305 = (4_i64 as u64);
            return Some(1097);
        }
        1097 => {
            l.v307 = ((l.v306 as i64).wrapping_neg());
            l.v308 = (memcmp(&[0_i64, (l.v301.wrapping_add(8_i64)), (l.v305 as i64)]) as i32);
            return Some(if ((l.v308 as i64) != 0_i64) { 1098 } else { 1099 });
        }
        1098 => {
            l.v307 = (l.v308 as i64);
            return Some(1099);
        }
        1099 => {
            l.v309 = (((if (l.v307 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v307 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v303 = (l.v303 as i64).wrapping_add(1_i64) as u64;
            l.v302 = (l.v302 as i64).wrapping_sub(24_i64);
            l.v301 = l.v304;
            return Some(if ((l.v309 as i64) == 1_i64) { 1088 } else { 1100 });
        }
        1100 => {
            return Some(if ((l.v309 as i64) != 0_i64) { 1101 } else { 1103 });
        }
        1101 => {
            return Some(1090);
        }
        1102 => {
            return Some(1103);
        }
        1103 => {
            l.v311 = (((l.v454 as i64).wrapping_add(0_i64)).wrapping_add((32_i64.wrapping_mul((l.v303 as i64)))));
            l.v10 = l.a1;
            return Some(if (l.v311 != 3_i64) { 1104 } else { 1122 });
        }
        1104 => {
            return Some(if (l.v311 == 2_i64) { 1105 } else { 1116 });
        }
        1105 => {
            l.v314 = (l.v311.wrapping_add(8_i64));
            return Some(if (l.v314 != 0_i64) { 1106 } else { 1110 });
        }
        1106 => {
            return Some(if (l.v314 == 1_i64) { 1107 } else { 1108 });
        }
        1107 => {
            l.v315 = ((l.v311.wrapping_add(16_i64)) as f64);
            return Some(1109);
        }
        1108 => {
            l.v315 = ((l.v311.wrapping_add(16_i64)) as f64);
            return Some(1109);
        }
        1109 => {
            return Some(1111);
        }
        1110 => {
            l.v316 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v311.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v315 = (((_mm_unpackhi_pd(&[(l.v316 as i64), (l.v316 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v316 as i64).wrapping_add(0_i64)))) as f64);
            return Some(1111);
        }
        1111 => {
            let _ = (((l.v455.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v455.wrapping_add(0_i64)).wrapping_add(1_i64)), 1_i64);
            let _ = (((l.v455.wrapping_add(1_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = sub_a07480(&[l.v455, (l.v315 as i64)]);
            l.v461 = ((l.v455.wrapping_add(0_i64)).wrapping_add(1_i64));
            l.v269 = (((l.v455.wrapping_add(0_i64)).wrapping_add(0_i64)) as u64);
            return Some(if ((l.v447 as i64) == -1_i64) { 1112 } else { 1114 });
        }
        1112 => {
            l.v462 = ((l.v455.wrapping_add(0_i64)).wrapping_add(0_i64));
            return Some(1136);
        }
        1113 => {
            return Some(1114);
        }
        1114 => {
            l.v462 = ((l.v455.wrapping_add(1_i64)).wrapping_add(0_i64));
            l.v290 = l.v445;
            return Some(1145);
        }
        1115 => {
            return Some(1116);
        }
        1116 => {
            l.v290 = l.v445;
            return Some(if ((l.v447 as i64) != -1_i64) { 1117 } else { 1119 });
        }
        1117 => {
            return Some(1084);
        }
        1118 => {
            return Some(1119);
        }
        1119 => {
            return Some(1120);
        }
        _ => None,
    }
}

// split-helper 29/30 | addr=0x7bfb60 | source=crates/kr-app/src/play/mod.rs:2199 | blocks=1120..1160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7bfb60_part28(l: &mut Locals7BFB60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1120 => {
            let _ = (((l.v459 as i64).wrapping_add(0_i64)), 1_i64);
            l.v269 = (-1_i64 as u64);
            l.v290 = 0_i64;
            l.v447 = (0_i64 as u64);
            return Some(1145);
        }
        1121 => {
            return Some(1122);
        }
        1122 => {
            l.v8 = (l.v311.wrapping_add(24_i64));
            return Some(if (l.v8 < 0_i64) { 1123 } else { 1125 });
        }
        1123 => {
            return Some(1180);
        }
        1124 => {
            return Some(1125);
        }
        1125 => {
            return Some(if (l.v8 != 0_i64) { 1126 } else { 1133 });
        }
        1126 => {
            l.v312 = (l.v311.wrapping_add(16_i64));
            l.v313 = malloc(&[(l.v311.wrapping_add(24_i64))]);
            return Some(if (l.v313 != 0_i64) { 1127 } else { 1129 });
        }
        1127 => {
            l.v461 = l.v313;
            let _ = memcpy(&[l.v313, l.v312, l.v8]);
            return Some(1134);
        }
        1128 => {
            return Some(1129);
        }
        1129 => {
            return Some(1130);
        }
        1130 => {
            let _ = sub_16c973(&[1_i64, l.v8]);
            return Some(1131);
        }
        1131 => {
            let _ = sub_16c973(&[8_i64, 32_i64]);
            return Some(1132);
        }
        1132 => {
            let _ = sub_172658(&[(l.v79 as i64), (l.v75 as i64), 0_i64]);
            return Some(1133);
        }
        1133 => {
            l.v461 = (0_i64.wrapping_add(1_i64));
            return Some(1134);
        }
        1134 => {
            l.v462 = l.v8;
            l.v269 = (l.v8 as u64);
            l.v290 = l.v445;
            return Some(if ((l.v447 as i64) == -1_i64) { 1135 } else { 1144 });
        }
        1135 => {
            return Some(1136);
        }
        1136 => {
            return Some(if ((l.v462.wrapping_sub(1_i64)) >= -2_i64) { 1137 } else { 1139 });
        }
        1137 => {
            return Some(1120);
        }
        1138 => {
            return Some(1139);
        }
        1139 => {
            let _ = free(&[l.v461]);
            l.v290 = 0_i64;
            let _ = (((l.v459 as i64).wrapping_add(0_i64)), 1_i64);
            l.v269 = (-1_i64 as u64);
            l.v447 = (0_i64 as u64);
            l.size = (-1_i64 as u64);
            return Some(if ((l.dest.wrapping_add(0_i64)) != 5_i64) { 1140 } else { 1143 });
        }
        1140 => {
            return Some(1141);
        }
        1141 => {
            l.v445 = l.v290;
            let _ = sub_5946b0(&[l.dest]);
            l.v296 = (0_i64 as u64);
            return Some(982);
        }
        1142 => {
            return Some(1143);
        }
        1143 => {
            return Some(1144);
        }
        1144 => {
            return Some(1145);
        }
        1145 => {
            l.v317 = (l.dest.wrapping_add(8_i64));
            return Some(if ((l.dest.wrapping_add(8_i64)) == 0_i64) { 1146 } else { 1149 });
        }
        1146 => {
            return Some(1147);
        }
        1147 => {
            l.size = (-1_i64 as u64);
            return Some(1141);
        }
        1148 => {
            return Some(1149);
        }
        1149 => {
            let _ = ((l.v466 as i64), (l.v269 as i64));
            l.v445 = l.v290;
            let _ = ((l.v460 as i64), (l.dest.wrapping_add(16_i64)));
            return Some(1150);
        }
        1150 => {
            l.v318 = (l.v317.wrapping_add(360_i64));
            let _ = (((l.v454 as i64).wrapping_add(0_i64)), l.v317);
            l.size = ((l.v317.wrapping_add(626_i64)) as u64);
            l.v319 = (3_i64.wrapping_mul((8_i64.wrapping_mul((l.size as i64)))));
            l.v320 = (-1_i64 as u64);
            return Some(1151);
        }
        1151 => {
            return Some(if (l.v319 == 0_i64) { 1152 } else { 1158 });
        }
        1152 => {
            l.v320 = ((l.size as i64) as u64);
            return Some(1153);
        }
        1153 => {
            l.v10 = l.a1;
            l.v310 = ((if ((l.v460 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = ((l.v460 as i64), ((l.v460 as i64).wrapping_sub(1_i64)));
            l.v290 = l.v445;
            return Some(if ((l.v310 as i64) != 0_i64) { 1154 } else { 1156 });
        }
        1154 => {
            l.size = (-1_i64 as u64);
            l.v269 = ((l.v466 as i64) as u64);
            return Some(1141);
        }
        1155 => {
            return Some(1156);
        }
        1156 => {
            l.v317 = (((l.v454 as i64).wrapping_add(0_i64)).wrapping_add(((8_i64.wrapping_mul((l.v320 as i64))).wrapping_add(632_i64))));
            return Some(1150);
        }
        1157 => {
            return Some(1158);
        }
        1158 => {
            l.v321 = (l.v318.wrapping_add(24_i64));
            l.v322 = ((l.v318.wrapping_add(16_i64)) as u64);
            l.v323 = (((l.v322 as i64).wrapping_sub(6_i64)) as u64);
            return Some(if ((l.v322 as i64) >= 6_i64) { 1159 } else { 1160 });
        }
        1159 => {
            l.v322 = (6_i64 as u64);
            return Some(1160);
        }
        _ => None,
    }
}

// split-helper 30/30 | addr=0x7bfb60 | source=crates/kr-app/src/play/mod.rs:2199 | blocks=1160..1190
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_7bfb60_part29(l: &mut Locals7BFB60, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_7c47e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a07480 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1160 => {
            l.v324 = ((l.v323 as i64).wrapping_neg());
            l.v325 = (memcmp(&[0_i64, (l.v318.wrapping_add(8_i64)), (l.v322 as i64)]) as i32);
            return Some(if ((l.v325 as i64) != 0_i64) { 1161 } else { 1162 });
        }
        1161 => {
            l.v324 = (l.v325 as i64);
            return Some(1162);
        }
        1162 => {
            l.v326 = (((if (l.v324 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v324 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v320 = (l.v320 as i64).wrapping_add(1_i64) as u64;
            l.v319 = (l.v319 as i64).wrapping_sub(24_i64);
            l.v318 = l.v321;
            return Some(if ((l.v326 as i64) == 1_i64) { 1151 } else { 1163 });
        }
        1163 => {
            return Some(if ((l.v326 as i64) != 0_i64) { 1164 } else { 1166 });
        }
        1164 => {
            return Some(1153);
        }
        1165 => {
            return Some(1166);
        }
        1166 => {
            l.v327 = (((l.v454 as i64).wrapping_add(0_i64)).wrapping_add((32_i64.wrapping_mul((l.v320 as i64)))));
            l.v328 = (l.v327 as i32);
            l.v10 = l.a1;
            return Some(if ((l.v328 as i64) == 2_i64) { 1167 } else { 1175 });
        }
        1167 => {
            l.v329 = (l.v327.wrapping_add(1_i64));
            l.v269 = ((l.v466 as i64) as u64);
            return Some(if (l.v329 == 2_i64) { 1168 } else { 1169 });
        }
        1168 => {
            l.v330 = ((l.v327.wrapping_add(2_i64)) as f64);
            return Some(1173);
        }
        1169 => {
            return Some(if (l.v329 == 1_i64) { 1170 } else { 1171 });
        }
        1170 => {
            l.v330 = ((l.v327.wrapping_add(2_i64)) as f64);
            return Some(1172);
        }
        1171 => {
            l.v333 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v327.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v330 = (((_mm_unpackhi_pd(&[(l.v333 as i64), (l.v333 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v333 as i64).wrapping_add(0_i64)))) as f64);
            return Some(1172);
        }
        1172 => {
            return Some(1173);
        }
        1173 => {
            let _ = (((l.v455.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v455.wrapping_add(0_i64)).wrapping_add(1_i64)), 1_i64);
            let _ = (((l.v455.wrapping_add(1_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = sub_a07480(&[l.v455, (l.v330 as i64)]);
            l.v465 = ((l.v455.wrapping_add(0_i64)).wrapping_add(1_i64));
            l.size = (((l.v455.wrapping_add(0_i64)).wrapping_add(0_i64)) as u64);
            l.v464 = (((l.v455.wrapping_add(1_i64)).wrapping_add(0_i64)) as u64);
            return Some(1183);
        }
        1174 => {
            return Some(1175);
        }
        1175 => {
            l.v269 = ((l.v466 as i64) as u64);
            return Some(if ((l.v328 as i64) != 3_i64) { 1176 } else { 1178 });
        }
        1176 => {
            l.size = (-1_i64 as u64);
            return Some(1183);
        }
        1177 => {
            return Some(1178);
        }
        1178 => {
            l.v107 = (l.v327.wrapping_add(3_i64));
            l.size = (l.v107 as u64);
            return Some(if (l.v107 < 0_i64) { 1179 } else { 1181 });
        }
        1179 => {
            return Some(1180);
        }
        1180 => {
            let _ = sub_16c9a0(&[l.v91, (l.v92 as i64), l.v107]);
            return Some(1181);
        }
        1181 => {
            return Some(if (l.v107 == 0_i64) { 1182 } else { 1185 });
        }
        1182 => {
            l.v465 = 1_i64;
            l.size = (0_i64 as u64);
            l.v464 = (0_i64 as u64);
            return Some(1183);
        }
        1183 => {
            l.v290 = l.v445;
            return Some(1141);
        }
        1184 => {
            return Some(1185);
        }
        1185 => {
            l.v331 = (l.v327.wrapping_add(2_i64));
            l.v332 = malloc(&[(l.size as i64)]);
            return Some(if (l.v332 != 0_i64) { 1186 } else { 1188 });
        }
        1186 => {
            l.v465 = l.v332;
            let _ = memcpy(&[l.v332, l.v331, (l.size as i64)]);
            l.v464 = ((l.size as i64) as u64);
            return Some(1183);
        }
        1187 => {
            return Some(1188);
        }
        1188 => {
            let _ = sub_16c973(&[1_i64, (l.size as i64)]);
            l._ret = sub_7c47e0(&[l.v430, l.v431]);
            return None;
        }
        1189 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x7bfb60 | size=19571B | source=crates/kr-app/src/play/mod.rs:2199
// attributed_module=kr_app::play | attr_crate=kr-app | attr_source=crates/kr-app/src/play/mod.rs:2179 | confidence=low (uncertain)
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_7bfb60(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: i64, mut a7: i64) -> i64 {
    let mut l = Locals7BFB60 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        dest: 0_i64,
        i: 0_i64,
        j: 0_u64,
        p_ptr: 0_i64,
        p_s2: 0_i64,
        result: 0_i64,
        s1: 0_i64,
        s1a: 0_i64,
        s1b: 0_i64,
        s1c: 0_i64,
        s1d: 0_i32,
        s1e: 0.0_f64,
        s1f: 0.0_f64,
        s1g: 0_i64,
        s1h: 0.0_f64,
        si128: 0_i128,
        size: 0_u64,
        src: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_u64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_u64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_u64,
        v112: 0_u64,
        v113: 0_i64,
        v114: 0_i32,
        v115: 0_i8,
        v116: 0_u64,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_u64,
        v12: 0_i64,
        v120: 0_u64,
        v121: 0_u64,
        v122: 0_i64,
        v123: 0_i32,
        v124: 0_i8,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0_u64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_u64,
        v131: 0_i64,
        v132: 0_u64,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_i64,
        v137: 0_i64,
        v138: 0_i64,
        v139: 0_i64,
        v14: false,
        v140: 0_i64,
        v141: 0_i64,
        v142: 0_u64,
        v143: 0_u64,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_u64,
        v147: 0_i64,
        v148: 0_u64,
        v149: 0_u64,
        v15: 0_i64,
        v150: 0_i64,
        v151: 0_i64,
        v152: 0_u64,
        v153: 0_u64,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_i64,
        v157: 0_u64,
        v158: 0_i64,
        v159: 0_u64,
        v16: 0_i64,
        v160: 0_i64,
        v161: 0_u64,
        v162: 0_u64,
        v163: 0_i64,
        v164: 0_u64,
        v165: 0_i64,
        v166: 0_i64,
        v167: 0_u64,
        v168: 0_u64,
        v169: 0_i64,
        v17: 0.0_f64,
        v170: 0_u64,
        v171: 0_i64,
        v172: 0_i64,
        v173: 0_u64,
        v174: 0_i64,
        v175: 0_i64,
        v176: 0_u64,
        v177: 0_i64,
        v178: 0_i128,
        v179: 0_i64,
        v18: 0_i64,
        v180: 0_u64,
        v181: 0_u64,
        v182: 0_i64,
        v183: 0_i64,
        v184: 0_i64,
        v185: 0_u64,
        v186: 0_u64,
        v187: 0_i64,
        v188: 0_i32,
        v189: 0_u64,
        v19: 0_u64,
        v190: 0_i64,
        v191: 0_i64,
        v192: 0_u64,
        v193: 0_i64,
        v194: 0_i64,
        v195: 0_u64,
        v196: 0_i64,
        v197: 0_i64,
        v198: 0_i64,
        v199: 0_i64,
        v20: 0_i64,
        v200: 0_i64,
        v201: 0_i64,
        v202: 0_i64,
        v203: 0_i64,
        v204: 0_i64,
        v205: 0_u32,
        v206: 0_i32,
        v207: 0_u32,
        v208: 0_i64,
        v209: 0_i64,
        v21: 0_i64,
        v210: 0_i64,
        v211: 0_i64,
        v212: 0_i64,
        v213: 0_i64,
        v214: 0_i64,
        v215: 0_i64,
        v216: 0_i64,
        v217: 0_i64,
        v218: 0_i128,
        v219: 0_i128,
        v22: 0_i64,
        v220: 0_u64,
        v221: 0_i64,
        v222: 0_u32,
        v223: 0_i32,
        v224: 0_u32,
        v225: 0_i32,
        v226: 0_i64,
        v227: 0.0_f64,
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
        v245: 0_i8,
        v246: 0_i32,
        v247: 0_i64,
        v248: 0_i64,
        v249: 0_i64,
        v25: 0_i64,
        v250: 0_i128,
        v251: 0_i64,
        v252: 0_i64,
        v253: 0_i64,
        v254: 0_u64,
        v255: 0_u64,
        v256: 0_i128,
        v257: 0_i64,
        v258: 0_i64,
        v259: 0_i128,
        v26: 0_i64,
        v260: 0_i64,
        v261: 0_i128,
        v262: 0_i128,
        v263: 0_i128,
        v264: 0_u64,
        v265: 0_u64,
        v266: 0_i64,
        v267: 0_i128,
        v268: 0_u64,
        v269: 0_u64,
        v27: 0_u64,
        v270: 0_i128,
        v271: 0_i128,
        v272: 0_i128,
        v273: 0_i128,
        v274: 0.0_f64,
        v275: 0_i128,
        v276: 0_i128,
        v277: 0_i128,
        v278: 0_i64,
        v279: 0_i64,
        v28: 0_i64,
        v280: 0_i64,
        v281: 0_i64,
        v282: 0_i64,
        v283: 0_u64,
        v284: 0_i64,
        v285: 0_u64,
        v286: 0_u64,
        v287: 0_i64,
        v288: 0_i32,
        v289: 0_i8,
        v29: 0_i64,
        v290: 0_i64,
        v291: 0_i64,
        v292: 0_i64,
        v293: 0_i64,
        v294: 0_i64,
        v295: 0_i64,
        v296: 0_u64,
        v297: 0_i64,
        v298: 0.0_f64,
        v299: 0_i128,
        v30: 0_i64,
        v300: 0_i64,
        v301: 0_i64,
        v302: 0_i64,
        v303: 0_u64,
        v304: 0_i64,
        v305: 0_u64,
        v306: 0_u64,
        v307: 0_i64,
        v308: 0_i32,
        v309: 0_i8,
        v31: 0_i64,
        v310: false,
        v311: 0_i64,
        v312: 0_i64,
        v313: 0_i64,
        v314: 0_i64,
        v315: 0.0_f64,
        v316: 0_i128,
        v317: 0_i64,
        v318: 0_i64,
        v319: 0_i64,
        v32: 0_i64,
        v320: 0_u64,
        v321: 0_i64,
        v322: 0_u64,
        v323: 0_u64,
        v324: 0_i64,
        v325: 0_i32,
        v326: 0_i8,
        v327: 0_i64,
        v328: 0_i32,
        v329: 0_i64,
        v33: 0_i64,
        v330: 0.0_f64,
        v331: 0_i64,
        v332: 0_i64,
        v333: 0_i128,
        v334: 0_i64,
        v335: 0_u64,
        v336: 0.0_f64,
        v337: 0_i128,
        v338: 0_u64,
        v339: 0_i128,
        v34: 0_u64,
        v340: 0_u64,
        v341: 0_i64,
        v342: 0_i64,
        v343: 0_i64,
        v344: 0_i64,
        v345: 0_u64,
        v346: 0_i128,
        v347: 0_i64,
        v348: 0_i64,
        v349: 0_i64,
        v35: false,
        v350: 0.0_f64,
        v351: 0_i64,
        v352: 0_i64,
        v353: 0_i64,
        v354: 0_i64,
        v355: 0_i64,
        v356: 0_i64,
        v357: 0_u8,
        v358: 0_u8,
        v359: 0.0_f64,
        v36: 0_i32,
        v360: 0.0_f64,
        v361: 0.0_f64,
        v362: 0_i64,
        v364: 0_i64,
        v365: 0_i64,
        v366: 0.0_f64,
        v367: 0_i64,
        v368: 0_i64,
        v369: 0_i64,
        v37: 0_i64,
        v370: 0_i64,
        v371: 0_i64,
        v373: 0_i128,
        v374: 0_i128,
        v376: 0_u64,
        v377: 0_i128,
        v379: 0_u64,
        v38: 0_i64,
        v380: 0_i64,
        v381: 0_i64,
        v382: 0_i64,
        v383: 0_i128,
        v384: 0_i64,
        v385: 0_i8,
        v386: 0_u8,
        v387: 0_i64,
        v388: 0_i64,
        v389: 0_i64,
        v39: 0_i64,
        v390: 0_i64,
        v391: 0_i64,
        v392: 0_i128,
        v393: 0_i64,
        v394: 0.0_f64,
        v395: false,
        v396: 0_i64,
        v397: 0_i8,
        v398: 0_i32,
        v399: 0_i32,
        v40: 0_i64,
        v400: 0_i8,
        v401: 0_i8,
        v402: 0_i64,
        v403: 0_i64,
        v404: 0_i64,
        v405: 0_i64,
        v406: 0_i64,
        v407: 0_i128,
        v408: 0.0_f64,
        v409: 0_i64,
        v41: 0_i64,
        v410: 0_i64,
        v411: 0_i64,
        v413: 0_i64,
        v414: 0_i64,
        v415: 0_i64,
        v416: 0_i64,
        v417: 0_i64,
        v418: 0_i64,
        v419: 0_i64,
        v42: 0.0_f64,
        v420: 0_u64,
        v422: 0_i64,
        v423: 0_i64,
        v424: 0_i64,
        v425: 0_i64,
        v426: 0_i64,
        v427: 0.0_f64,
        v428: 0_i64,
        v429: 0_i64,
        v43: 0_i64,
        v430: 0_i64,
        v431: 0_i64,
        v44: 0_u32,
        v442: 0_u64,
        v443: 0_i64,
        v445: 0_i64,
        v446: 0_u64,
        v447: 0_u64,
        v448: 0_i64,
        v449: 0_i64,
        v45: 0_u32,
        v450: 0_i64,
        v451: 0_i128,
        v452: 0_i128,
        v453: 0_i128,
        v454: 0_i128,
        v455: 0_i64,
        v456: 0_i64,
        v457: 0_i128,
        v458: 0_i64,
        v459: 0_i128,
        v46: 0_u32,
        v460: 0_i128,
        v461: 0_i64,
        v462: 0_i64,
        v463: 0_i64,
        v464: 0_u64,
        v465: 0_i64,
        v466: 0_i128,
        v467: 0_i64,
        v469: 0_i128,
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
        v487: 0_i128,
        v488: 0_i64,
        v489: 0_u64,
        v49: 0_i64,
        v490: 0_u64,
        v491: 0_i64,
        v492: 0_i64,
        v493: 0_i64,
        v494: 0_i64,
        v495: 0_i64,
        v496: 0_i64,
        v497: 0_i64,
        v498: 0_i64,
        v499: 0_i64,
        v50: 0_i64,
        v500: 0_i64,
        v501: 0_i64,
        v502: 0_u64,
        v503: 0_u64,
        v504: 0_i64,
        v505: 0_i64,
        v506: 0_i64,
        v507: 0_i64,
        v508: 0_i64,
        v509: 0.0_f64,
        v51: 0_i64,
        v510: 0_i64,
        v511: 0_i32,
        v512: 0_i64,
        v513: 0_i64,
        v514: 0_i64,
        v515: 0_i32,
        v516: 0_i32,
        v517: 0_i128,
        v518: 0_i128,
        v519: 0_i32,
        v52: 0.0_f64,
        v520: 0_i64,
        v521: 0_i64,
        v522: 0_i64,
        v523: 0_i8,
        v524: 0_i64,
        v525: 0_i64,
        v526: 0_i8,
        v527: 0_i64,
        v528: 0_i64,
        v529: 0_i8,
        v53: 0_i64,
        v530: 0_i64,
        v531: 0_i64,
        v532: 0_i8,
        v533: 0_i64,
        v534: 0_i64,
        v535: 0_i8,
        v536: 0_i64,
        v537: 0_i64,
        v538: 0_i8,
        v539: 0_i64,
        v54: 0_u8,
        v540: 0_i64,
        v541: 0_i8,
        v542: 0_i64,
        v543: 0_i64,
        v544: 0_i8,
        v545: 0_i64,
        v546: 0_i64,
        v547: 0_i8,
        v548: 0_i64,
        v549: 0_i64,
        v55: 0_i64,
        v550: 0_i8,
        v551: 0_i64,
        v552: 0_i64,
        v553: 0_i8,
        v554: 0_i64,
        v555: 0_i64,
        v556: 0_i8,
        v557: 0_i64,
        v558: 0_i64,
        v559: 0_i8,
        v56: 0.0_f64,
        v560: 0_i64,
        v561: 0_i64,
        v562: 0_i8,
        v563: 0_i64,
        v564: 0_i64,
        v565: 0_i8,
        v566: 0_i128,
        v567: 0_i8,
        v568: 0_i64,
        v569: 0_i64,
        v57: 0_u8,
        v570: 0_i128,
        v571: 0_i64,
        v572: 0_i64,
        v573: 0_i32,
        v574: 0_i64,
        v575: 0_i32,
        v576: 0_i8,
        v577: 0_i32,
        v578: 0_i8,
        v579: 0_i64,
        v58: 0_i64,
        v582: 0_i128,
        v583: 0_i64,
        v586: 0_i64,
        v587: 0_i64,
        v588: 0_i64,
        v589: 0_i64,
        v59: 0_u64,
        v590: 0_i64,
        v591: 0_i64,
        v592: 0_i64,
        v593: 0_i64,
        v594: 0_i64,
        v595: 0_i64,
        v596: 0_i64,
        v597: 0_i64,
        v598: 0_i64,
        v599: 0_i64,
        v60: 0_i128,
        v600: 0_i64,
        v601: 0_i64,
        v602: 0_i64,
        v603: 0_i64,
        v61: 0_i128,
        v63: 0_i64,
        v65: 0_i128,
        v67: 0_i64,
        v68: 0_i32,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_u64,
        v75: 0_u64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i32,
        v79: 0_u64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_u64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_u64,
        v86: 0_u32,
        v87: 0_u32,
        v88: 0_u32,
        v89: 0_u32,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_u64,
        v94: 0_i128,
        v95: 0_u64,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0_u64,
        v99: 0_u64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_7bfb60_part0(&mut l, _pc),
            1 => sub_7bfb60_part1(&mut l, _pc),
            2 => sub_7bfb60_part2(&mut l, _pc),
            3 => sub_7bfb60_part3(&mut l, _pc),
            4 => sub_7bfb60_part4(&mut l, _pc),
            5 => sub_7bfb60_part5(&mut l, _pc),
            6 => sub_7bfb60_part6(&mut l, _pc),
            7 => sub_7bfb60_part7(&mut l, _pc),
            8 => sub_7bfb60_part8(&mut l, _pc),
            9 => sub_7bfb60_part9(&mut l, _pc),
            10 => sub_7bfb60_part10(&mut l, _pc),
            11 => sub_7bfb60_part11(&mut l, _pc),
            12 => sub_7bfb60_part12(&mut l, _pc),
            13 => sub_7bfb60_part13(&mut l, _pc),
            14 => sub_7bfb60_part14(&mut l, _pc),
            15 => sub_7bfb60_part15(&mut l, _pc),
            16 => sub_7bfb60_part16(&mut l, _pc),
            17 => sub_7bfb60_part17(&mut l, _pc),
            18 => sub_7bfb60_part18(&mut l, _pc),
            19 => sub_7bfb60_part19(&mut l, _pc),
            20 => sub_7bfb60_part20(&mut l, _pc),
            21 => sub_7bfb60_part21(&mut l, _pc),
            22 => sub_7bfb60_part22(&mut l, _pc),
            23 => sub_7bfb60_part23(&mut l, _pc),
            24 => sub_7bfb60_part24(&mut l, _pc),
            25 => sub_7bfb60_part25(&mut l, _pc),
            26 => sub_7bfb60_part26(&mut l, _pc),
            27 => sub_7bfb60_part27(&mut l, _pc),
            28 => sub_7bfb60_part28(&mut l, _pc),
            29 => sub_7bfb60_part29(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
