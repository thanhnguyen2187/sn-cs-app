fn uadd_ok(x: u32, y: u32) -> bool {
    let sum = x + y;
    sum >= x && sum >= y
}


fn main() {
    println!("{}", uadd_ok(10, 20));
    println!("{}", uadd_ok(u32::MAX, 1));
    // panic since overflow-ed
    println!("{}", uadd_ok(u32::MAX, 0));
}
