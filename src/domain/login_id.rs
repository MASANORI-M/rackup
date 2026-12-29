//! 6 桁のログインID。フレームワークに依存しない純粋な関数だけを置く（乱数の取得と重複の確認は、呼ぶ側が行う）。

/// ログインIDの桁数。
pub const LENGTH: usize = 6;

/// 文字列の中から、先頭の `LENGTH` 個の ASCII の数字を取り出して、ログインIDにする。先頭の 0 は残す。
///
/// 数字が `LENGTH` 個に満たなければ `None`。乱数の文字列（英数字）から、偏りなく数字だけを取るのに使う。
pub fn from_random_text(source: &str) -> Option<String> {
    let digits: String = source.chars().filter(char::is_ascii_digit).take(LENGTH).collect();

    (digits.len() == LENGTH).then_some(digits)
}

/// `id` が、ちょうど `LENGTH` 桁の ASCII の数字かどうか。全角の数字や空白は認めない。
pub fn is_valid(id: &str) -> bool {
    id.len() == LENGTH && id.chars().all(|c| c.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_the_first_six_digits_and_skips_other_characters() {
        assert_eq!(from_random_text("a1b2c3d4e5f6g7").as_deref(), Some("123456"));
    }

    #[test]
    fn keeps_leading_zeros() {
        assert_eq!(from_random_text("x0y0z0123").as_deref(), Some("000123"));
    }

    #[test]
    fn needs_six_digits() {
        assert_eq!(from_random_text("ab12cd345"), None);
        assert_eq!(from_random_text(""), None);
    }

    #[test]
    fn does_not_treat_non_ascii_digits_as_digits() {
        assert_eq!(from_random_text("１２３４５６"), None);
    }

    #[test]
    fn validates_exactly_six_ascii_digits() {
        assert!(is_valid("000000"));
        assert!(is_valid("482019"));
        assert!(!is_valid("48201"));
        assert!(!is_valid("4820190"));
        assert!(!is_valid("48201a"));
        assert!(!is_valid(" 48201"));
        assert!(!is_valid("４８２０１９"));
    }
}
