fn f(x: i8) {
    let sx = (x << 4) >> 4;              // x interpreted as a 4-bit signed value
    let neg = (x << 4).wrapping_neg() >> 4;
    println!("{:#X} {} {} {:#X}", sx, sx, neg, neg);
}


fn main() {
    for x in [2, 3, 9, 0xB, 0xC] {
        f(x);
    }
}