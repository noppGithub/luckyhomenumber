//! The address-number reading, ported from the original Python `Homenumber` class.

use serde::Serialize;

/// Whether the reduced number is a good, bad or unexplained one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Good,
    Bad,
    OutOfScope,
}

impl Verdict {
    /// The wording the original library used in its message.
    pub fn as_text(self) -> &'static str {
        match self {
            Verdict::Good => "good",
            Verdict::Bad => "bad",
            Verdict::OutOfScope => "out of scope",
        }
    }
}

/// The full reading for one address.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Reading {
    pub address: String,
    pub number: u32,
    pub verdict: Verdict,
    pub reason: &'static str,
    pub message: String,
}

/// Reasons for the good numbers (1, 2, 4, 5, 6, 9).
pub fn good_reason(num: u32) -> Option<&'static str> {
    Some(match num {
        1 => "บ้านนั้นจักมีความเจริญรุ่งเรืองทำมาหากินคล่องหากเป็นข้าราชการจะได้ เป็นใหญ่เป็นโตเป็นผู้มากด้วยบริวารหรือพูดแบบรวมๆภาษาพระคือเป็นผู้ที่มี บุญบารมีตามผลของการพยากรณ์",
        2 => "บ้านจะทำมาหาเลี้ยงชีพไปได้ แต่อาจจะขัดข้องบ้าง มีหนี้สินพอตัว",
        4 => "บ้านนั้นเหมาะแก่การเป็นบ้านพ่อค้าแม่ขาย",
        5 => "ปานกลางไม่ว่าผู้อาศัยจะอาชีพใดก็ตาม",
        6 => "บ้านนี้เหมาะแก่การค้าขายมากกว่าอาชีพอื่น จะอยู่ได้เพราะอาชีพการค้าอย่างเดียวเท่านั้นหากทำราชการอาจไม่ดีเท่าที่ควรนัก",
        9 => "ดีมากทำการอันใดจักมีคนมาคอยเสนอตัวรับใช้ใกล้ชิดปรับทุกข์ผูกมิตรเสมอ เป็นมงคลนักแล",
        _ => return None,
    })
}

/// Reasons for the bad numbers (3, 7, 8).
pub fn bad_reason(num: u32) -> Option<&'static str> {
    Some(match num {
        3 => "บ้านนี้จะเกิดการขัดแย้งอยู่ตลอดเวลาภายในบ้าน หรือมีคนป่วยถึงต้องเข้าโรงหมอรอผ่าตัดอยู่บ่อยครั้ง",
        7 => "ตกเลขที่บ้านโจร ทำมาหากินเหนื่อยสายตัวแทบขาดแต่ไม่เคยเหลือ ชักหน้าไม่ถึงหลัง ทำอะไรก็หมด",
        8 => "เป็นเรื่องราหู หากดวงคนในบ้านดีจะส่งผลดีเลิศ หากดวงคนในบ้านไม่ดีจะทำให้ตกทุกข์หนัก หรือดวงคนในบ้านไม่แข็งจริงก็จะเกิดเหตุไม่คาดคิดเช่นเป็นทุกข์ หักหลัง ผิดหวัง ชู้สาว",
        _ => return None,
    })
}

/// Reason given when the address reduces to 0.
pub const ZERO_REASON: &str = "The 0 number has no explanation";

/// Add up the digits of the address (anything that isn't a decimal digit counts as 0)
/// and keep adding until a single digit is left.
///
/// A single-digit address such as "7" reads as 7. (The Python version returned 0 for
/// any one-character address because it skipped its loop.)
pub fn calc_num(address: &str) -> u32 {
    let mut num: u32 = address
        .chars()
        .filter_map(decimal_value)
        .fold(0u32, |acc, d| acc.saturating_add(d));
    while num > 9 {
        num = digit_sum(num);
    }
    num
}

/// Code points of the zero in every Unicode block of ten decimal digits (Unicode 15.1).
/// Python's `int()` accepts any of these, so Thai digits such as "๑๒" count, as they did
/// in the original library.
const DECIMAL_ZEROS: [u32; 68] = [
    0x0030, 0x0660, 0x06F0, 0x07C0, 0x0966, 0x09E6, 0x0A66, 0x0AE6, 0x0B66, 0x0BE6, 0x0C66, 0x0CE6,
    0x0D66, 0x0DE6, 0x0E50, 0x0ED0, 0x0F20, 0x1040, 0x1090, 0x17E0, 0x1810, 0x1946, 0x19D0, 0x1A80,
    0x1A90, 0x1B50, 0x1BB0, 0x1C40, 0x1C50, 0xA620, 0xA8D0, 0xA900, 0xA9D0, 0xA9F0, 0xAA50, 0xABF0,
    0xFF10, 0x104A0, 0x10D30, 0x11066, 0x110F0, 0x11136, 0x111D0, 0x112F0, 0x11450, 0x114D0,
    0x11650, 0x116C0, 0x11730, 0x118E0, 0x11950, 0x11C50, 0x11D50, 0x11DA0, 0x11F50, 0x16A60,
    0x16AC0, 0x16B50, 0x1D7CE, 0x1D7D8, 0x1D7E2, 0x1D7EC, 0x1D7F6, 0x1E140, 0x1E2F0, 0x1E4F0,
    0x1E950, 0x1FBF0,
];

/// The value of a decimal digit in any script, or `None` for anything else.
fn decimal_value(c: char) -> Option<u32> {
    let cp = c as u32;
    DECIMAL_ZEROS
        .iter()
        .find(|&&zero| cp >= zero && cp < zero + 10)
        .map(|&zero| cp - zero)
}

fn digit_sum(mut n: u32) -> u32 {
    let mut s = 0;
    while n > 0 {
        s += n % 10;
        n /= 10;
    }
    s
}

/// Read an address the way `Homenumber.is_good_address()` did, but return the result
/// instead of printing it.
pub fn check(address: &str) -> Reading {
    let number = calc_num(address);
    let (verdict, reason) = if let Some(r) = good_reason(number) {
        (Verdict::Good, r)
    } else if let Some(r) = bad_reason(number) {
        (Verdict::Bad, r)
    } else {
        (Verdict::OutOfScope, ZERO_REASON)
    };
    let message = format!(
        "Your address number {address} is {} because {reason}",
        verdict.as_text()
    );
    Reading {
        address: address.to_string(),
        number,
        verdict,
        reason,
        message,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normal_case_from_original_test() {
        // 1+4+8+8+1+8+6 = 36 -> 9
        let r = check("1488/186");
        assert_eq!(r.number, 9);
        assert_eq!(r.verdict, Verdict::Good);
        assert!(r
            .message
            .starts_with("Your address number 1488/186 is good because "));
    }

    #[test]
    fn bad_case_from_original_test() {
        let r = check("/");
        assert_eq!(r.number, 0);
        assert_eq!(r.verdict, Verdict::OutOfScope);
        assert_eq!(
            r.message,
            "Your address number / is out of scope because The 0 number has no explanation"
        );
    }

    #[test]
    fn every_digit_maps_to_the_right_verdict() {
        for (n, v) in [
            (1, Verdict::Good),
            (2, Verdict::Good),
            (3, Verdict::Bad),
            (4, Verdict::Good),
            (5, Verdict::Good),
            (6, Verdict::Good),
            (7, Verdict::Bad),
            (8, Verdict::Bad),
            (9, Verdict::Good),
        ] {
            // "1" repeated n times sums to n.
            let addr = "1".repeat(n as usize);
            let r = check(&addr);
            assert_eq!(r.number, n, "address {addr}");
            assert_eq!(r.verdict, v, "address {addr}");
        }
    }

    #[test]
    fn non_digits_count_as_zero() {
        assert_eq!(calc_num("12/3 ซอย 4"), 1); // 1+2+3+4 = 10 -> 1
        assert_eq!(calc_num(""), 0);
        assert_eq!(calc_num("abc"), 0);
        assert_eq!(calc_num("๑๒/๓"), 6); // Thai digits count, as Python's int() reads them
        assert_eq!(calc_num("²"), 0); // superscripts are not decimal digits
    }

    #[test]
    fn single_digit_address_reads_as_itself() {
        assert_eq!(calc_num("7"), 7);
        assert_eq!(check("7").verdict, Verdict::Bad);
    }

    #[test]
    fn repeated_reduction() {
        // 9*11 = 99 -> 18 -> 9
        assert_eq!(calc_num("99999999999"), 9);
    }
}
