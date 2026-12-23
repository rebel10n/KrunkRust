// IDA 0xf0e0c4
// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// ida-pro-9.4 hex-rays bulk dump
// crate: kr-services
// source: crates/kr-services/src/loadout.rs
// fn: sub_f0e0c4
// addr: 0xf0e0c4 (0xf0e0c4-0xf0e0de, 26 B)

char __fastcall sub_F0E0C4(char a1)
{
  unsigned __int8 v1; // di
  char result; // al

  v1 = a1 - 1;
  result = -1;
  if ( v1 <= 0xDu )
    return byte_2E8C7A0[v1];
  return result;
}
