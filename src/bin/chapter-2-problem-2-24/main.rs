fn f_1(x: u8) -> u8 {
    ((x << 4) // convert to 4-bit value
        << 1) // truncate one bit to be a 3-bit value
        >> 5 // convert back to original 8-bit value
}

fn f_3(x: i8) -> i8 {
    ((x << 4) // convert to 4-bit value
        << 1) // truncate one bit to be a 3-bit value
        >> 5 // convert back to original 8-bit value
}

fn main() {
    let xs = [1, 3, 5, 12, 14];
    for x in xs {
        println!("{:#X} {:#X}", x, f_1(x));
    }
    println!();

    for x in xs {
        println!("{} {}", x, f_1(x));
    }
    println!();

    let xs = [1, 3, 5, -4, -2];
    for x in xs {
        println!("{} {}", x, f_3(x));
    }
}
