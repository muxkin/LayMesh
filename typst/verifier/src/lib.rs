// Typst preview only: CRC32 checks for accidental edits. The builder uses SHA-256.
#[link(wasm_import_module = "typst_env")]
extern "C" {
    fn wasm_minimal_protocol_write_args_to_buffer(ptr: *mut u8);
    fn wasm_minimal_protocol_send_result_to_host(ptr: *const u8, len: usize);
}

fn receive(len: usize) -> Vec<u8> {
    let mut buf = vec![0; len];
    unsafe { wasm_minimal_protocol_write_args_to_buffer(buf.as_mut_ptr()) };
    buf
}
fn send(output: &str, error: i32) -> i32 {
    unsafe { wasm_minimal_protocol_send_result_to_host(output.as_ptr(), output.len()) };
    error
}
#[no_mangle]
pub extern "C" fn checksum(len: usize) -> i32 {
    send(&crc32fast::hash(&receive(len)).to_string(), 0)
}

fn read_record(buf: &mut [u8]) -> Option<String> {
    let tag = b"<lm:Build>";
    let start = buf.windows(tag.len()).rposition(|x| x == tag)? + tag.len();
    let end = start + buf[start..].iter().position(|&b| b == b'<')?;
    let text = std::str::from_utf8(&buf[start..end]).ok()?.to_owned();
    let (hashes, fields) = text.split_once('|')?;
    if hashes.len() != 72 {
        return None;
    }
    buf[start..start + 72].fill(b'0');
    if format!("{:08x}", crc32fast::hash(buf)) != hashes.get(..8)? {
        return None;
    }
    Some(fields.to_owned())
}

#[no_mangle]
pub extern "C" fn record(len: usize) -> i32 {
    match read_record(&mut receive(len)) {
        Some(text) => send(&text, 0),
        None => send(
            "LayMesh PDF missing or damaged. Run laymesh typst build main.typ",
            1,
        ),
    }
}
