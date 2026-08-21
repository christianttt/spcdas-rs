use spcdas_rs::decoder::decode_one;
use spcdas_rs::formatter::format_instruction;
use spcdas_rs::spc::{Config, Spc};

fn fmt_at(pc: u16, bytes: &[u8]) -> String {
    fmt_at_with(pc, bytes, Config::default())
}

fn fmt_at_with(pc: u16, bytes: &[u8], config: Config) -> String {
    let mut spc = Spc::new(config, pc, pc);
    spc.load_rom(bytes, pc);
    let decoded = decode_one(&spc, pc).expect("decode failed");
    format_instruction(&decoded, &spc)
}

#[test]
fn nop() {
    assert_eq!(fmt_at(0, &[0x00]), "0000: 00        nop");
}
#[test]
fn push_psw() {
    assert_eq!(fmt_at(0, &[0x0D]), "0000: 0d        push  psw");
}
#[test]
fn pop_a() {
    assert_eq!(fmt_at(0, &[0xAE]), "0000: ae        pop   a");
}
#[test]
fn mov_x_a() {
    assert_eq!(fmt_at(0, &[0x5D]), "0000: 5d        mov   x,a");
}
#[test]
fn mov_sp_x() {
    assert_eq!(fmt_at(0, &[0xBD]), "0000: bd        mov   sp,x");
}
#[test]
fn or_x_y_indirect_pair() {
    assert_eq!(fmt_at(0, &[0x19]), "0000: 19        or    (x),(y)");
}
#[test]
fn brk() {
    assert_eq!(fmt_at(0, &[0x0F]), "0000: 0f        brk");
}
#[test]
fn stop() {
    assert_eq!(fmt_at(0, &[0xFF]), "0000: ff        stop");
}
#[test]
fn cmp_x_imm() {
    assert_eq!(fmt_at(0, &[0xC8, 0x10]), "0000: c8 10     cmp   x,#$10");
}
#[test]
fn mov_y_imm() {
    assert_eq!(fmt_at(0, &[0x8D, 0x42]), "0000: 8d 42     mov   y,#$42");
}
#[test]
fn mov_a_imm() {
    assert_eq!(fmt_at(0, &[0xE8, 0x55]), "0000: e8 55     mov   a,#$55");
}
#[test]
fn or_a_dp() {
    assert_eq!(fmt_at(0, &[0x04, 0x30]), "0000: 04 30     or    a,$30");
}
#[test]
fn mov_dp_a() {
    assert_eq!(fmt_at(0, &[0xC4, 0x30]), "0000: c4 30     mov   $30,a");
}
#[test]
fn mov_a_dp() {
    assert_eq!(fmt_at(0, &[0xE4, 0x30]), "0000: e4 30     mov   a,$30");
}
#[test]
fn mov_x_dp() {
    assert_eq!(fmt_at(0, &[0xF8, 0x30]), "0000: f8 30     mov   x,$30");
}
#[test]
fn mov_y_dp() {
    assert_eq!(fmt_at(0, &[0xEB, 0x30]), "0000: eb 30     mov   y,$30");
}
#[test]
fn movw_ya_dp() {
    assert_eq!(fmt_at(0, &[0xBA, 0x30]), "0000: ba 30     movw  ya,$30");
}
#[test]
fn movw_dp_ya() {
    assert_eq!(fmt_at(0, &[0xDA, 0x30]), "0000: da 30     movw  $30,ya");
}
#[test]
fn or_a_abs() {
    assert_eq!(
        fmt_at(0, &[0x05, 0x34, 0x12]),
        "0000: 05 34 12  or    a,$1234"
    );
}
#[test]
fn jmp_abs() {
    assert_eq!(
        fmt_at(0, &[0x5F, 0x00, 0x10]),
        "0000: 5f 00 10  jmp   $1000"
    );
}
#[test]
fn call_abs() {
    assert_eq!(
        fmt_at(0, &[0x3F, 0x34, 0x12]),
        "0000: 3f 34 12  call  $1234"
    );
}
#[test]
fn mov_abs_a() {
    assert_eq!(
        fmt_at(0, &[0xC5, 0x34, 0x12]),
        "0000: c5 34 12  mov   $1234,a"
    );
}
#[test]
fn mov_a_abs() {
    assert_eq!(
        fmt_at(0, &[0xE5, 0x34, 0x12]),
        "0000: e5 34 12  mov   a,$1234"
    );
}
#[test]
fn cmp_x_abs() {
    assert_eq!(
        fmt_at(0, &[0x1E, 0x34, 0x12]),
        "0000: 1e 34 12  cmp   x,$1234"
    );
}
#[test]
fn asl_abs() {
    assert_eq!(
        fmt_at(0, &[0x0C, 0x34, 0x12]),
        "0000: 0c 34 12  asl   $1234"
    );
}
#[test]
fn tset1_abs() {
    assert_eq!(
        fmt_at(0, &[0x0E, 0x34, 0x12]),
        "0000: 0e 34 12  tset1 $1234"
    );
}
#[test]
fn mov_a_dpx() {
    assert_eq!(fmt_at(0, &[0xF4, 0x30]), "0000: f4 30     mov   a,$30+x");
}
#[test]
fn mov_dpx_a() {
    assert_eq!(fmt_at(0, &[0xD4, 0x30]), "0000: d4 30     mov   $30+x,a");
}
#[test]
fn mov_y_dpx() {
    assert_eq!(fmt_at(0, &[0xFB, 0x30]), "0000: fb 30     mov   y,$30+x");
}
#[test]
fn mov_dpx_y() {
    assert_eq!(fmt_at(0, &[0xDB, 0x30]), "0000: db 30     mov   $30+x,y");
}
#[test]
fn mov_x_dpy() {
    assert_eq!(fmt_at(0, &[0xF9, 0x30]), "0000: f9 30     mov   x,$30+y");
}
#[test]
fn mov_dpy_x() {
    assert_eq!(fmt_at(0, &[0xD9, 0x30]), "0000: d9 30     mov   $30+y,x");
}
#[test]
fn mov_a_absx() {
    assert_eq!(
        fmt_at(0, &[0xF5, 0x00, 0x20]),
        "0000: f5 00 20  mov   a,$2000+x"
    );
}
#[test]
fn mov_absx_a() {
    assert_eq!(
        fmt_at(0, &[0xD5, 0x00, 0x20]),
        "0000: d5 00 20  mov   $2000+x,a"
    );
}
#[test]
fn mov_absy_a() {
    assert_eq!(
        fmt_at(0, &[0xD6, 0x00, 0x20]),
        "0000: d6 00 20  mov   $2000+y,a"
    );
}
#[test]
fn jmp_absx_indirect() {
    assert_eq!(
        fmt_at(0, &[0x1F, 0x00, 0x20]),
        "0000: 1f 00 20  jmp   ($2000+x)"
    );
}
#[test]
fn mov_x_indirect_a() {
    assert_eq!(fmt_at(0, &[0xC6]), "0000: c6        mov   (x),a");
}
#[test]
fn mov_a_x_indirect() {
    assert_eq!(fmt_at(0, &[0xE6]), "0000: e6        mov   a,(x)");
}
#[test]
fn mov_x_auto_inc_a() {
    assert_eq!(fmt_at(0, &[0xAF]), "0000: af        mov   (x)+,a");
}
#[test]
fn mov_a_x_auto_inc() {
    assert_eq!(fmt_at(0, &[0xBF]), "0000: bf        mov   a,(x)+");
}
#[test]
fn mov_a_dpx_indirect() {
    assert_eq!(fmt_at(0, &[0xE7, 0x30]), "0000: e7 30     mov   a,($30+x)");
}
#[test]
fn mov_dpx_indirect_a() {
    assert_eq!(fmt_at(0, &[0xC7, 0x30]), "0000: c7 30     mov   ($30+x),a");
}
#[test]
fn mov_a_dpy_indirect() {
    assert_eq!(fmt_at(0, &[0xF7, 0x30]), "0000: f7 30     mov   a,($30)+y");
}
#[test]
fn mov_dpy_indirect_a() {
    assert_eq!(fmt_at(0, &[0xD7, 0x30]), "0000: d7 30     mov   ($30)+y,a");
}
#[test]
fn bra_forward() {
    assert_eq!(fmt_at(0x0002, &[0x2F, 0x05]), "0002: 2f 05     bra   $0009");
}
#[test]
fn bne_backward() {
    assert_eq!(fmt_at(0x0010, &[0xD0, 0xFC]), "0010: d0 fc     bne   $000e");
}
#[test]
fn bra_unresolved() {
    let config = Config {
        show_addr: true,
        show_hex: true,
        resolve_rel: false,
    };
    assert_eq!(
        fmt_at_with(0x0002, &[0x2F, 0x05], config),
        "0002: 2f 05     bra   $05"
    );
}
#[test]
fn dbnz_y_rel() {
    assert_eq!(
        fmt_at(0x0000, &[0xFE, 0x05]),
        "0000: fe 05     dbnz  y,$0007"
    );
}
#[test]
fn dbnz_dp_rel() {
    assert_eq!(
        fmt_at(0x0010, &[0x6E, 0x30, 0x05]),
        "0010: 6e 30 05  dbnz  $30,$0018"
    );
}
#[test]
fn cbne_dpx_rel() {
    assert_eq!(
        fmt_at(0x0010, &[0xDE, 0x30, 0x05]),
        "0010: de 30 05  cbne  $30+x,$0018"
    );
}
#[test]
fn set0_dp() {
    assert_eq!(fmt_at(0, &[0x02, 0x30]), "0000: 02 30     set0  $30");
}
#[test]
fn clr3_dp() {
    assert_eq!(fmt_at(0, &[0x72, 0x30]), "0000: 72 30     clr3  $30");
}
#[test]
fn bbs0_dp_rel() {
    assert_eq!(
        fmt_at(0x0010, &[0x03, 0x30, 0x05]),
        "0010: 03 30 05  bbs0  $30,$0018"
    );
}
#[test]
fn or1_c_mbit() {
    assert_eq!(
        fmt_at(0, &[0x0A, 0x00, 0x20]),
        "0000: 0a 00 20  or1   c,$0400,0"
    );
}
#[test]
fn or1_c_not_mbit() {
    assert_eq!(
        fmt_at(0, &[0x2A, 0x00, 0x20]),
        "0000: 2a 00 20  or1   c,!($0400,0)"
    );
}
#[test]
fn mov1_c_mbit() {
    assert_eq!(
        fmt_at(0, &[0xAA, 0x00, 0x30]),
        "0000: aa 00 30  mov1  c,$0600,0"
    );
}
#[test]
fn mov1_mbit_c() {
    assert_eq!(
        fmt_at(0, &[0xCA, 0x04, 0x08]),
        "0000: ca 04 08  mov1  $0100,4,c"
    );
}
#[test]
fn not1_mbit() {
    assert_eq!(
        fmt_at(0, &[0xEA, 0x00, 0x20]),
        "0000: ea 00 20  not1  $0400,0"
    );
}
#[test]
fn or_dp_dp() {
    assert_eq!(
        fmt_at(0, &[0x09, 0x20, 0x30]),
        "0000: 09 20 30  or    ($30),($20)"
    );
}
#[test]
fn or_dp_imm() {
    assert_eq!(
        fmt_at(0, &[0x18, 0x42, 0x30]),
        "0000: 18 42 30  or    $30,#$42"
    );
}
#[test]
fn tcall_0() {
    assert_eq!(fmt_at(0, &[0x01]), "0000: 01        tcall 0");
}
#[test]
fn tcall_15() {
    assert_eq!(fmt_at(0, &[0xF1]), "0000: f1        tcall 15");
}
#[test]
fn pcall() {
    assert_eq!(fmt_at(0, &[0x4F, 0x20]), "0000: 4f 20     pcall $20");
}
#[test]
fn no_addr() {
    let config = Config {
        show_addr: false,
        show_hex: true,
        resolve_rel: true,
    };
    assert_eq!(fmt_at_with(0, &[0x00], config), "00        nop");
}
#[test]
fn no_hex() {
    let config = Config {
        show_addr: true,
        show_hex: false,
        resolve_rel: true,
    };
    assert_eq!(fmt_at_with(0, &[0x00], config), "0000: nop");
}
#[test]
fn no_addr_no_hex() {
    let config = Config {
        show_addr: false,
        show_hex: false,
        resolve_rel: true,
    };
    assert_eq!(fmt_at_with(0, &[0x5D], config), "mov   x,a");
}
