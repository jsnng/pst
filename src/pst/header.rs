/// 2.2.2.6 HEADER
use crate::pst::types::*;
use crate::pst::common::*;

pub const DW_MAGIC: Dword = [0x21, 0x42, 0x44, 0x4e]; // "!BDN"
pub const W_MAGIC_CLIENT: Word = [0x53, 0x4d];
pub const W_VER_CLIENT: Word = [0x13, 0x00]; // 19
pub const B_PLATFORM_CREATE: u8 = 0x01;
pub const B_PLATFORM_ACCESS: u8 = 0x01;
pub const DW_ALIGN: Dword = [0u8; 4];

pub const RGB_FM: [u8; 128] = [0xff; 128];
pub const RGB_FP: [u8; 128] = [0xff; 128];
pub const B_SENTINEL: u8 = 0x80;
pub const RGB_RESERVED: [u8; 2] = [0u8; 2];
pub const ULL_RESERVED: [u8; 8] = [0u8; 8];
pub const DW_RESERVED: Dword = [0u8; 4];

pub const RGB_RESERVED2:  [u8; 3] = [0u8; 3];
pub const B_RESERVED: u8 = 0u8;
pub const RGB_RESERVED3: [u8; 32] = [0u8; 32];

// pub wVer_LTU = {
//     ANSI = 14,
//     UNCODE = 23,
//     WIP = 37,
// }

#[derive(Default)]
#[repr(u32)]
pub enum NidIb {
    #[default]
    NormalFolder = 0x400,
    SearchFolder = 0x4000,
    NormalMessage = 0x10000,
    AssocMessage = 0x8000,
}

#[repr(u8)]
pub enum CryptMethod {
    None = 0x00,
    Permute = 0x01,
    Cyclic = 0x02,
    Edpcrypted = 0x10,
}

#[repr(C)]
pub struct Unicode {
    // dwMagic: u32, // 1
    dw_crc_partial: Dword, // 2

    // dwMagicClient: u16, // 3
    w_ver: Word,

    // wVerClient: u16, // 4
    // bPlatformCreate: u8,
    // bPlatformAccess: u8,

    // dwReserved1: u32, // 5
    // dwReserved2: u32, // 6
    // bidUnused: [u8; 8] // 8

    bid_next_p: [u8; 8],
    dw_unique: Dword,
    rgnid: [u8; 128],
    // qwUnused: [u8, 8],
    root: [u8; 72],
    // dwAlign: Dword, 
    // rgbFM: [u8; 128],
    // rgbFP: [u8; 128],
    // bSentinel: u8,
    b_crypt_method: CryptMethod,
    // rgbReserved: [u8, 2]
    bid_next_b: [u8; 8],
    dw_crc_full: Dword,
    // rgbReserved2:  [u8; 3],
    // bReserved: u8,
    // rgbReserved3: [u8; 32],
}

#[repr(C)]
pub struct Ansi {
    // dwMagic: u32, // 1
    dw_crc_partial: Dword, // 2

    // dwMagicClient: u16, // 3
    w_ver: Word,

    // wVerClient: u16, // 4
    // bPlatformCreate: u8,
    // bPlatformAccess: u8,

    // dwReserved1: u32, // 5
    // dwReserved2: u32, // 6
    bid_next_b: Dword,
    bid_next_p: Dword,

    dw_unique: Dword,
    rgnid: [u8; 128],
    // qwUnused: [u8, 8],

    root: [u8; 40],
    // rgbFM: [u8; 128],
    // rgbFP: [u8; 128],
    // bSentinel: u8,
    b_crypt_method: CryptMethod,
    // rgbReserved: [u8, 2]
    // ullReserved: [u8; 8],
    // dwReserved: Dword,
    // rgbReserved2:  [u8; 3],
    // bReserved: u8,
    // rgbReserved3: [u8; 32],
}