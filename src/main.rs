use std::env;
use std::os::raw::{c_int, c_void};

type JBlock = [i16; 64];

unsafe extern "C" {
    fn jr_create_decompress() -> *mut c_void;
    fn jr_create_compress() -> *mut c_void;
    fn jr_destroy_decompress(cinfo: *mut c_void);
    fn jr_destroy_compress(cinfo: *mut c_void);
    fn jr_read_header(cinfo: *mut c_void, require_image: c_int) -> c_int;
    fn jr_read_coefficients(cinfo: *mut c_void) -> *mut *mut c_void;
    fn jr_copy_critical_parameters(src: *mut c_void, dst: *mut c_void);
    fn jr_write_coefficients(cinfo: *mut c_void, coef: *mut *mut c_void);
    fn jr_finish_compress(cinfo: *mut c_void);
    fn jr_finish_decompress(cinfo: *mut c_void);
    fn jr_copy_markers_setup(cinfo: *mut c_void, option: c_int);
    fn jr_copy_markers_execute(src: *mut c_void, dst: *mut c_void, option: c_int);
    fn jr_num_components(cinfo: *mut c_void) -> c_int;
    fn jr_comp_h_samp(cinfo: *mut c_void, ci: c_int) -> c_int;
    fn jr_comp_v_samp(cinfo: *mut c_void, ci: c_int) -> c_int;
    fn jr_comp_height_blocks(cinfo: *mut c_void, ci: c_int) -> c_int;
    fn jr_comp_width_blocks(cinfo: *mut c_void, ci: c_int) -> c_int;
    fn jr_access_virt_barray(cinfo: *mut c_void, coef: *mut *mut c_void, ci: c_int, vsamp: c_int) -> *mut c_void;
    fn jr_mem_src(cinfo: *mut c_void, buffer: *mut u8, size: usize);
    fn jr_mem_dest(cinfo: *mut c_void, outbuffer: *mut *mut u8, outsize: *mut usize);
}

const OP_CDELTA: i32 = 1;
const OP_COPY: i32 = 2;
const OP_INSERT: i32 = 3;
const OP_DELETE: i32 = 4;

fn is_number(s: &str) -> bool {
    let bytes = s.as_bytes();
    if bytes.is_empty() { return false; }
    let mut i = 0;
    if bytes[0] == b'-' { i = 1; if bytes.len() == 1 { return false; } }
    bytes[i..].iter().all(|b| b.is_ascii_digit())
}

fn transform(
    srcinfo: *mut c_void,
    coef_arrays: *mut *mut c_void,
    dest_row: i32,
    dest_col: i32,
    dest_h: i32,
    dest_w: i32,
    op: i32,
    args: &[String],
) {
    let mut comp = 0i32;
    let mut dc = 0i32;
    let mut dv = 0i32;
    let mut dh = 0i32;
    let mut n = 0i32;

    if op == OP_CDELTA {
        comp = args[0].parse().unwrap();
        dc = args[1].parse().unwrap();
    } else if op == OP_COPY {
        dv = args[0].parse().unwrap();
        dh = args[1].parse().unwrap();
    } else if op == OP_INSERT || op == OP_DELETE {
        n = args[0].parse().unwrap();
    }

    let reverse_order = if op == OP_INSERT {
        true
    } else if op == OP_COPY {
        (dv < 0 && dh <= 0) || (dh < 0 && dv <= 0)
    } else {
        false
    };

    let num_comp = unsafe { jr_num_components(srcinfo) };
    for ci in 0..num_comp {
        if op == OP_CDELTA && ci != comp {
            continue;
        }
        let h_samp = unsafe { jr_comp_h_samp(srcinfo, ci) };
        let v_samp = unsafe { jr_comp_v_samp(srcinfo, ci) };
        let height_in_blocks = unsafe { jr_comp_height_blocks(srcinfo, ci) };
        let width_in_blocks = unsafe { jr_comp_width_blocks(srcinfo, ci) };

        let buf = unsafe { jr_access_virt_barray(srcinfo, coef_arrays, ci, v_samp) } as *mut *mut JBlock;

        for block_y in 0..height_in_blocks {
            let by = if reverse_order { height_in_blocks - block_y - 1 } else { block_y };
            for block_x in 0..width_in_blocks {
                let bx = if reverse_order { width_in_blocks - block_x - 1 } else { block_x };

                if dest_h == 0 {
                    let lhs = ((by / v_samp * width_in_blocks + bx) / h_samp) as i32;
                    let base = (dest_row * width_in_blocks / h_samp + dest_col) as i32;
                    if lhs < base {
                        continue;
                    }
                    if dest_w > 0 {
                        let rhs = (dest_w + base) as i32;
                        if lhs > rhs {
                            continue;
                        }
                    }
                } else {
                    if by / v_samp < dest_row {
                        continue;
                    }
                    if dest_h > 0 && by / v_samp >= dest_row + dest_h {
                        continue;
                    }
                    if bx / h_samp < dest_col {
                        continue;
                    }
                    if dest_w > 0 && bx / h_samp >= dest_col + dest_w {
                        continue;
                    }
                }

                let row_ptr = unsafe { *buf.offset(by as isize) }; // JBlockRow
                let block_ptr = unsafe { row_ptr.offset(bx as isize) }; // *mut JBlock
                let block = unsafe { &mut *block_ptr };

                for i in 0..64usize {
                    if op == OP_CDELTA && i != 0 {
                        // d=0 always
                        continue;
                    }
                    if op == OP_DELETE {
                        let mut nx = bx + n * h_samp;
                        let ny = by + (nx / width_in_blocks) * v_samp;
                        nx = nx % width_in_blocks;
                        if ny < height_in_blocks {
                            let src_row = unsafe { *buf.offset(ny as isize) };
                            let src_block = unsafe { *src_row.offset(nx as isize) };
                            block[i] = src_block[i];
                        }
                    } else if op == OP_INSERT {
                        let mut nx = n * h_samp + width_in_blocks - 1 - bx;
                        let ny = by - (nx / width_in_blocks) * v_samp;
                        nx = width_in_blocks - (nx % width_in_blocks) - 1;
                        if ny >= 0 {
                            let src_row = unsafe { *buf.offset(ny as isize) };
                            let src_block = unsafe { *src_row.offset(nx as isize) };
                            block[i] = src_block[i];
                        }
                    } else if op == OP_COPY {
                        let ny = by + v_samp * dv;
                        let nx = bx + h_samp * dh;
                        if ny >= 0 && nx >= 0 && ny < height_in_blocks && nx < width_in_blocks {
                            let src_row = unsafe { *buf.offset(ny as isize) };
                            let src_block = unsafe { *src_row.offset(nx as isize) };
                            block[i] = src_block[i];
                        }
                    }
                    if op == OP_CDELTA {
                        block[i] += dc as i16;
                    }
                }
            }
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        eprintln!("jpegrepair version 0.20220110");
        eprintln!("Usage:");
        eprintln!("{} infile outfile OP ...", args.get(0).map(|s| s.as_str()).unwrap_or("jpegrepair"));
        std::process::exit(1);
    }

    let infilename = args[1].clone();
    let outfilename = args[2].clone();

    let rest: Vec<String> = args[3..].to_vec();

    let srcinfo = unsafe { jr_create_decompress() };
    let dstinfo = unsafe { jr_create_compress() };

    let input_bytes = std::fs::read(&infilename).unwrap_or_else(|e| { eprintln!("read input failed: {}", e); std::process::exit(1); });
    unsafe { jr_mem_src(srcinfo, input_bytes.as_ptr() as *mut u8, input_bytes.len()) };
    unsafe { jr_copy_markers_setup(srcinfo, 2) };
    unsafe { jr_read_header(srcinfo, 1); }

    let coef_arrays = unsafe { jr_read_coefficients(srcinfo) };
    unsafe { jr_copy_critical_parameters(srcinfo, dstinfo) };

    let mut dest_row = 0i32;
    let mut dest_col = 0i32;
    let mut dest_h = -1i32;
    let mut dest_w = -1i32;

    let mut i = 0usize;
    while i < rest.len() {
        if rest[i] == "dest" {
            i += 1;
            if i + 1 >= rest.len() {
                eprintln!("dest arguments: BY BX [ BN ]");
                break;
            }
            dest_row = rest[i].parse().unwrap();
            i += 1;
            dest_col = rest[i].parse().unwrap();
            i += 1;
            if i < rest.len() && is_number(&rest[i]) {
                dest_h = rest[i].parse().unwrap();
                i += 1;
                if i < rest.len() && is_number(&rest[i]) {
                    dest_w = rest[i].parse().unwrap();
                    i += 1;
                } else {
                    dest_w = dest_h;
                    dest_h = 0;
                }
            } else {
                dest_h = 0;
            }
            continue;
        }

        let op = if rest[i] == "copy" {
            i += 1;
            OP_COPY
        } else if rest[i] == "cdelta" {
            i += 1;
            OP_CDELTA
        } else if rest[i] == "insert" {
            i += 1;
            OP_INSERT
        } else if rest[i] == "delete" {
            i += 1;
            OP_DELETE
        } else {
            eprintln!("unsupported {}", rest[i]);
            break;
        };

        let arg_count = if op == OP_COPY || op == OP_CDELTA { 2 } else { 1 };
        if i + arg_count > rest.len() {
            eprintln!("not enough args");
            break;
        }
        let op_args: Vec<String> = rest[i..i + arg_count].to_vec();
        transform(srcinfo, coef_arrays, dest_row, dest_col, dest_h, dest_w, op, &op_args);
        i += arg_count;
    }

    let mut outbuf: *mut u8 = std::ptr::null_mut();
    let mut outsize: usize = 0;
    unsafe { jr_mem_dest(dstinfo, &mut outbuf, &mut outsize) };

    unsafe { jr_write_coefficients(dstinfo, coef_arrays) };
    unsafe { jr_copy_markers_execute(srcinfo, dstinfo, 2) };
    unsafe { jr_finish_compress(dstinfo) };

    let out_bytes = unsafe { std::slice::from_raw_parts(outbuf, outsize) };
    std::fs::write(&outfilename, out_bytes).unwrap_or_else(|e| { eprintln!("write output failed: {}", e); std::process::exit(1); });

    unsafe { jr_destroy_compress(dstinfo) };
    unsafe { jr_finish_decompress(srcinfo) };
    unsafe { jr_destroy_decompress(srcinfo) };
    // outbuf is freed by jpeg_destroy_compress
}
