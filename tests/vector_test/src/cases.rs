// Copyright 2026 The fast-float2-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The cases of the vector test, and what the library gives for them, as text. This file compiles against this library
// and against the Rust crate, through `crate::partial64`, `crate::partial32`, `crate::whole64` and `crate::whole32`,
// so what it writes says where they differ.

pub const GROUPS: usize = 10;

pub const NAMES: [&str; 10] = [
    "names and malformed texts",
    "known hard cases",
    "f64 integer halfways",
    "f32 integer halfways",
    "f64 fraction halfways",
    "f32 fraction halfways",
    "random decimals, short",
    "random decimals, many digits",
    "numbers with a tail",
    "long decimals",
];

const ODD: [&str; 59] = [
    "", "+", "-", ".", "+.", "-.", "e", "e5", ".e5", "1e", "1e+", "1e-", "1E+x", "1.e5", "1.5e", "1..5", "1.5.5",
    "01", "1_000", " 1", "1 ", "0x10", "inf", "INF", "-Inf", "+inF", "infinity", "INFINITY", "-Infinity", "infinit",
    "infinityx", "infx", "in", "i", "nan", "NAN", "-nan", "+NaN", "nan(123)", "na", "nanx", "infinite", "1\u{e9}",
    "\u{e9}", "1e+05", "1e0005", "1e99999999999999999999", "1e-99999999999999999999", "0e99999999999999999999",
    "++1", "-+1", "+-1", "--1", "-.5", "+5.", "1e5e5", "1.5E-3.5", "iNfInItY", "nAn",
];

const HARD: [&str; 46] = [
    "2.2250738585072011e-308", "2.2250738585072012e-308", "2.2250738585072014E-308", "4.9406564584124654e-324",
    "2.4703282292062327e-324", "2.4703282292062328e-324", "1.7976931348623157e308", "1.7976931348623158e308",
    "1.7976931348623159e308", "179769313486231580793728971405301e276", "9007199254740993", "9007199254740992.5",
    "0.1", "0.3", "1e23", "8.98846567431158e307", "4.940656458412465441765687928682213723651e-324",
    "7.2057594037927933e16", "1e-400", "1e400", "123456789012345678901234567890",
    "0.000000000000000000000000000000000000000000001", "3.4028235e38", "3.4028236e38", "1.17549435e-38", "1.4e-45",
    "7.0e-46", "7.006492321624085e-46", "3.4028235677973366e38", "340282356779733661637539395458142568448",
    "1.00000005960464477539062499", "1.000000059604644775390625", "1.00000005960464477539062501", "1.448997445238699",
    "0e0", "-0", "-0.0e-999", "00000000000000000000000001", ".5", "5.", "+.5e+3", "4.4501477170144023e-308",
    "2.2250738585072011360574097967091319759348195463516456480234261097248222220210769455165295239081350879141491589130396211068700864386945946455276572074078206217433799881410632673292535522868813721490129811224514518898490572223072852551331557550159143974763979834118019993239625482890171070818506906306666559949382757725720157630626906633326475653000092458883164330377797918696120494973903778297049050510806099407302629371289589500035837999672072543043602840788957717961509455167482434710307026091446215722898802581825451803257070188608721131280795122334262883686223215037756666225039825343359745688844239002654981983854879482922068947216898310996983658468140228542433306603398508864458040010349339704275671864433837704860378616227717385456230658746790140867233276367187499e-308",
    "1e-45", "1.401298464324817e-45", "0.7006492321624085354618647916449580656401309709382578858785341419448955413429303e-45",
];

// A fixed stream of numbers, so that both programs see the same cases.
struct Stream {
    state: u64,
}

impl Stream {
    fn new(seed: u64) -> Stream {
        Stream { state: seed }
    }

    fn next(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }
}

fn shown64(r: Option<(u64, usize)>) -> String {
    match r {
        Some((bits, n)) => format!("{:016x}/{}", bits, n),
        None => "err".to_string(),
    }
}

fn shown32(r: Option<(u32, usize)>) -> String {
    match r {
        Some((bits, n)) => format!("{:08x}/{}", bits, n),
        None => "err".to_string(),
    }
}

fn whole64(r: Option<u64>) -> String {
    match r {
        Some(bits) => format!("{:016x}", bits),
        None => "err".to_string(),
    }
}

fn whole32(r: Option<u32>) -> String {
    match r {
        Some(bits) => format!("{:08x}", bits),
        None => "err".to_string(),
    }
}

// One line: the text, then what both parsers of both widths give.
fn line(text: &[u8]) -> String {
    format!(
        "{} {} {} {} {}",
        String::from_utf8_lossy(text),
        shown64(crate::partial64(text)),
        shown32(crate::partial32(text)),
        whole64(crate::whole64(text)),
        whole32(crate::whole32(text))
    )
}

fn push_number(out: &mut Vec<u8>, v: u64) {
    let text = format!("{}", v);
    out.extend_from_slice(text.as_bytes());
}

// The decimal text of odd / 2^k, which ends in 5.
fn exact_half(odd: u64, k: usize) -> Vec<u8> {
    // Little-endian decimal digits of odd * 5^k.
    let mut digits: Vec<u8> = Vec::new();
    let mut v = odd;
    while v > 0 {
        digits.push((v % 10) as u8);
        v /= 10;
    }
    let mut j = 0;
    while j < k {
        let mut carry: u32 = 0;
        let mut i = 0;
        while i < digits.len() {
            let d = digits[i] as u32 * 5 + carry;
            digits[i] = (d % 10) as u8;
            carry = d / 10;
            i += 1;
        }
        while carry > 0 {
            digits.push((carry % 10) as u8);
            carry /= 10;
        }
        j += 1;
    }
    while digits.len() <= k {
        digits.push(0);
    }
    let mut out = Vec::new();
    let mut i = digits.len();
    while i > 0 {
        i -= 1;
        out.push(b'0' + digits[i]);
        if i == k {
            out.push(b'.');
        }
    }
    out
}

fn halves(lines: &mut Vec<String>, text: &[u8]) {
    lines.push(line(text));
    let mut above = text.to_vec();
    above.push(b'1');
    lines.push(line(&above));
    let mut below = text.to_vec();
    let last = below.len() - 1;
    below[last] = b'4';
    below.extend_from_slice(b"9999999999");
    lines.push(line(&below));
}

fn random_decimal(st: &mut Stream, most: u64) -> Vec<u8> {
    let mut t = Vec::new();
    let sign = st.next() % 4;
    if sign == 0 {
        t.push(b'-');
    } else if sign == 1 {
        t.push(b'+');
    }
    let digits = 1 + st.next() % most;
    let point = st.next() % (digits + 2);
    let mut i = 0;
    while i < digits {
        if i == point {
            t.push(b'.');
        }
        t.push(b'0' + (st.next() % 10) as u8);
        i += 1;
    }
    if point == digits {
        t.push(b'.');
    }
    let mark = st.next() % 4;
    if mark != 0 {
        t.push(if mark == 1 { b'E' } else { b'e' });
        let s = st.next() % 3;
        if s == 0 {
            t.push(b'-');
        } else if s == 1 {
            t.push(b'+');
        }
        push_number(&mut t, st.next() % 400);
    }
    t
}

pub fn group(number: usize) -> Vec<String> {
    let mut lines = Vec::new();
    if number == 0 {
        for t in ODD.iter() {
            lines.push(line(t.as_bytes()));
        }
    } else if number == 1 {
        for t in HARD.iter() {
            lines.push(line(t.as_bytes()));
        }
    } else if number == 2 || number == 3 {
        // Between two floats past the last whole one, halfway is a whole number: (2m + 1) 2^(k - 1).
        let mut st = Stream::new(0x9E37_79B9_7F4A_7C15 + number as u64);
        let wide = number == 2;
        let mut c = 0;
        while c < 4000 {
            let m = if wide { (1u64 << 52) | (st.next() >> 12) } else { (1u64 << 23) | (st.next() >> 41) };
            let most = if wide { 11 } else { 40 };
            let k = 1 + st.next() % most;
            let v = (2 * m + 1) << (k - 1);
            let mut t = Vec::new();
            push_number(&mut t, v - 1);
            lines.push(line(&t));
            let mut t = Vec::new();
            push_number(&mut t, v);
            lines.push(line(&t));
            let mut t = Vec::new();
            push_number(&mut t, v + 1);
            lines.push(line(&t));
            c += 1;
        }
    } else if number == 4 || number == 5 {
        // Halfway between two floats below one: (2m + 1) / 2^k, written out exactly.
        let mut st = Stream::new(0x2545_F491_4F6C_DD1D + number as u64);
        let wide = number == 4;
        let mut c = 0;
        while c < 600 {
            let m = if wide { (1u64 << 52) | (st.next() >> 12) } else { (1u64 << 23) | (st.next() >> 41) };
            let k = if c % 2 == 0 {
                1 + (st.next() % 64) as usize
            } else if wide {
                1 + (st.next() % 1130) as usize
            } else {
                1 + (st.next() % 180) as usize
            };
            let text = exact_half(2 * m + 1, k);
            halves(&mut lines, &text);
            c += 1;
        }
    } else if number == 6 || number == 7 {
        let mut st = Stream::new(0x1234_5678_9ABC_DEF1 + number as u64);
        let most = if number == 6 { 20 } else { 60 };
        let mut c = 0;
        while c < 30000 {
            let t = random_decimal(&mut st, most);
            lines.push(line(&t));
            c += 1;
        }
    } else if number == 8 {
        let tails: [&str; 14] = ["", "x", "e", "e+", "E-", ".", "..", "+1", "-", " ", "e5x", "\u{e9}", "inf", "_1"];
        let mut st = Stream::new(0x0F1E_2D3C_4B5A_6978);
        let mut c = 0;
        while c < 10000 {
            let mut t = random_decimal(&mut st, 18);
            t.extend_from_slice(tails[(st.next() % 14) as usize].as_bytes());
            lines.push(line(&t));
            c += 1;
        }
    } else {
        let mut st = Stream::new(0x5DEE_CE66_D1CE_4E5B);
        let mut c = 0;
        while c < 300 {
            let t = random_decimal(&mut st, 900);
            lines.push(line(&t));
            c += 1;
        }
    }
    lines
}
