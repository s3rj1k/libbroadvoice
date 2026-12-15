extern "C" {
    fn bitstream_put(
        s: *mut bitstream_state_t,
        c: *mut uint8_t,
        value: uint32_t,
        bits: ::core::ffi::c_int,
    );
    fn bitstream_get(
        s: *mut bitstream_state_t,
        c: *const uint8_t,
        bits: ::core::ffi::c_int,
    ) -> uint32_t;
    fn bitstream_flush(s: *mut bitstream_state_t, c: *mut uint8_t);
    fn bitstream_init(s: *mut bitstream_state_t) -> *mut bitstream_state_t;
}
pub type __uint8_t = u8;
pub type __int16_t = i16;
pub type __uint32_t = u32;
pub type int16_t = __int16_t;
pub type uint8_t = __uint8_t;
pub type uint32_t = __uint32_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct BV32_Bit_Stream {
    pub lspidx: [int16_t; 3],
    pub ppidx: int16_t,
    pub bqidx: int16_t,
    pub gidx: [int16_t; 2],
    pub qvidx: [int16_t; 20],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct bitstream_state_t {
    pub bitstream: uint32_t,
    pub residue: ::core::ffi::c_int,
    pub pos: ::core::ffi::c_int,
}
#[no_mangle]
pub unsafe extern "C" fn bv32_bitpack(
    mut PackedStream: *mut uint8_t,
    mut BitStruct: *mut BV32_Bit_Stream,
) -> ::core::ffi::c_int {
    let mut bs: bitstream_state_t = bitstream_state_t {
        bitstream: 0,
        residue: 0,
        pos: 0,
    };
    let mut i: ::core::ffi::c_int = 0;
    bitstream_init(&raw mut bs);
    bitstream_put(
        &raw mut bs,
        PackedStream,
        (*BitStruct).lspidx[0 as ::core::ffi::c_int as usize] as uint32_t,
        7 as ::core::ffi::c_int,
    );
    bitstream_put(
        &raw mut bs,
        PackedStream,
        (*BitStruct).lspidx[1 as ::core::ffi::c_int as usize] as uint32_t,
        5 as ::core::ffi::c_int,
    );
    bitstream_put(
        &raw mut bs,
        PackedStream,
        (*BitStruct).lspidx[2 as ::core::ffi::c_int as usize] as uint32_t,
        5 as ::core::ffi::c_int,
    );
    bitstream_put(
        &raw mut bs,
        PackedStream,
        (*BitStruct).ppidx as uint32_t,
        8 as ::core::ffi::c_int,
    );
    bitstream_put(
        &raw mut bs,
        PackedStream,
        (*BitStruct).bqidx as uint32_t,
        5 as ::core::ffi::c_int,
    );
    bitstream_put(
        &raw mut bs,
        PackedStream,
        (*BitStruct).gidx[0 as ::core::ffi::c_int as usize] as uint32_t,
        5 as ::core::ffi::c_int,
    );
    bitstream_put(
        &raw mut bs,
        PackedStream,
        (*BitStruct).gidx[1 as ::core::ffi::c_int as usize] as uint32_t,
        5 as ::core::ffi::c_int,
    );
    i = 0 as ::core::ffi::c_int;
    while i < 20 as ::core::ffi::c_int {
        bitstream_put(
            &raw mut bs,
            PackedStream,
            (*BitStruct).qvidx[i as usize] as uint32_t,
            6 as ::core::ffi::c_int,
        );
        i += 1;
    }
    bitstream_flush(&raw mut bs, PackedStream);
    return bs.pos;
}
#[no_mangle]
pub unsafe extern "C" fn bv32_bitunpack(
    mut PackedStream: *const uint8_t,
    mut BitStruct: *mut BV32_Bit_Stream,
) {
    let mut bs: bitstream_state_t = bitstream_state_t {
        bitstream: 0,
        residue: 0,
        pos: 0,
    };
    let mut i: ::core::ffi::c_int = 0;
    bitstream_init(&raw mut bs);
    (*BitStruct).lspidx[0 as ::core::ffi::c_int as usize] =
        bitstream_get(&raw mut bs, PackedStream, 7 as ::core::ffi::c_int) as int16_t;
    (*BitStruct).lspidx[1 as ::core::ffi::c_int as usize] =
        bitstream_get(&raw mut bs, PackedStream, 5 as ::core::ffi::c_int) as int16_t;
    (*BitStruct).lspidx[2 as ::core::ffi::c_int as usize] =
        bitstream_get(&raw mut bs, PackedStream, 5 as ::core::ffi::c_int) as int16_t;
    (*BitStruct).ppidx =
        bitstream_get(&raw mut bs, PackedStream, 8 as ::core::ffi::c_int) as int16_t;
    (*BitStruct).bqidx =
        bitstream_get(&raw mut bs, PackedStream, 5 as ::core::ffi::c_int) as int16_t;
    (*BitStruct).gidx[0 as ::core::ffi::c_int as usize] =
        bitstream_get(&raw mut bs, PackedStream, 5 as ::core::ffi::c_int) as int16_t;
    (*BitStruct).gidx[1 as ::core::ffi::c_int as usize] =
        bitstream_get(&raw mut bs, PackedStream, 5 as ::core::ffi::c_int) as int16_t;
    i = 0 as ::core::ffi::c_int;
    while i < 20 as ::core::ffi::c_int {
        (*BitStruct).qvidx[i as usize] =
            bitstream_get(&raw mut bs, PackedStream, 6 as ::core::ffi::c_int) as int16_t;
        i += 1;
    }
}
