//! The only unsafe boundary. Blood borrows each slice for the duration of a call.
unsafe extern "C" {
    fn vault_schema(kind: u64, out: *mut u8, len: usize) -> u64;
    fn vault_sensitive(name: *const u8, len: usize) -> i32;
    fn vault_access(kind: i32, reprompt: i32, shared: i32, deleted: i32) -> i32;
    fn vault_rank(
        title: *const u8,
        n: usize,
        extra: *const u8,
        m: usize,
        q: *const u8,
        k: usize,
        kind: i32,
        filter: i32,
        favorite: i32,
        otp: i32,
    ) -> i32;
    fn vault_challenge(msg: *const u8, n: usize, providers: i32) -> i32;
    fn vault_can_submit(email: *const u8, n: usize, pw: u64, step: i32, code: u64) -> i32;
    fn vault_expired(seconds: u64, minutes: u64) -> i32;
    fn vault_otp_options(digits: u64, period: u64, bytes: u64) -> i32;
    fn vault_move(selected: i32, count: i32, delta: i32) -> i32;
    fn vault_revision(a: *const u8, n: usize, b: *const u8, m: usize) -> i32;
}
pub fn schema(kind: i32) -> Option<(String, Vec<String>)> {
    let mut out = [0; 512];
    let n = unsafe { vault_schema(kind as u64, out.as_mut_ptr(), out.len()) } as usize;
    let (group, fields) = std::str::from_utf8(out.get(..n)?).ok()?.split_once(':')?;
    Some((
        group.into(),
        fields
            .split(',')
            .filter(|s| !s.is_empty())
            .map(String::from)
            .collect(),
    ))
}
pub fn sensitive(s: &str) -> bool {
    unsafe { vault_sensitive(s.as_ptr(), s.len()) != 0 }
}
pub fn access(kind: i32, reprompt: i32, shared: bool, deleted: bool) -> bool {
    unsafe { vault_access(kind, reprompt, shared.into(), deleted.into()) != 0 }
}
pub fn rank(
    title: &str,
    extra: &str,
    q: &str,
    kind: i32,
    filter: i32,
    favorite: bool,
    otp: bool,
) -> i32 {
    unsafe {
        vault_rank(
            title.as_ptr(),
            title.len(),
            extra.as_ptr(),
            extra.len(),
            q.as_ptr(),
            q.len(),
            kind,
            filter,
            favorite.into(),
            otp.into(),
        )
    }
}
pub fn challenge(s: &str, providers: i32) -> i32 {
    unsafe { vault_challenge(s.as_ptr(), s.len(), providers) }
}
pub fn can_submit(email: &str, pw: usize, step: i32, code: usize) -> bool {
    unsafe { vault_can_submit(email.as_ptr(), email.len(), pw as u64, step, code as u64) != 0 }
}
pub fn expired(seconds: u64, minutes: u64) -> bool {
    unsafe { vault_expired(seconds, minutes) != 0 }
}
pub fn valid_otp(digits: usize, period: u64, bytes: usize) -> bool {
    unsafe { vault_otp_options(digits as u64, period, bytes as u64) != 0 }
}
pub fn navigate(selected: i32, count: usize, delta: i32) -> i32 {
    unsafe { vault_move(selected, count as i32, delta) }
}
pub fn revision(a: &str, b: &str) -> bool {
    unsafe { vault_revision(a.as_ptr(), a.len(), b.as_ptr(), b.len()) != 0 }
}
