fn f(x: i8, y: i8, w: u8) {
    let shift_n = 8 - w;

    let sum_1 = x + y;
    let sum_2 = ((x + y) << shift_n) >> shift_n;
    let case: i8 = match (sum_1 < 0, sum_1 == sum_2) {
        (true, false) => 1,  // negative overflow
        (true, true) => 2,   // negative, no overflow
        (false, true) => 3,  // non-negative, no overflow
        (false, false) => 4, // positive overflow
    };
    println!("{} {} {} {} {}", x, y, sum_1, sum_2, case);
    println!("{:#b} {:#b} {:#b} {:#b}", x, y, sum_1, sum_2);
}

fn from_bits(bits: u8, w: u8) -> i8 {
    let s = 8 - w;
    ((bits << s) as i8) >> s
}

fn main() {
    // f(-8, -5, 4);
    // f(-8, -8, 4);
    // f(-8, 5, 4);
    // f(2, 5, 4);
    // f(5, 5, 4);

    f(from_bits(0b10100, 5), from_bits(0b10001, 5), 5);
    f(from_bits(0b11000, 5), from_bits(0b11000, 5), 5);
    f(from_bits(0b10111, 5), from_bits(0b01000, 5), 5);
    f(from_bits(0b00010, 5), from_bits(0b00101, 5), 5);
    f(from_bits(0b01100, 5), from_bits(0b00100, 5), 5);
}
