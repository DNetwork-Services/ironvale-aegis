/// Minutes since midnight. Equal times mean "always". A window may cross midnight.
pub fn active(now: u32, start: u32, end: u32) -> bool {
    if start == end {
        true
    } else if start < end {
        (start..end).contains(&now)
    } else {
        now >= start || now < end
    }
}

#[cfg(test)]
mod tests {
    use super::active;

    #[test]
    fn windows() {
        assert!(active(0, 0, 0));
        assert!(active(600, 540, 1080));
        assert!(!active(1080, 540, 1080));
        assert!(active(30, 1320, 360));
        assert!(!active(720, 1320, 360));
    }
}
