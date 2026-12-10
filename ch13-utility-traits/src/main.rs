struct Appellation {
    name: String,
    nicknames: Vec<String>,
}

impl Drop for Appellation {
    fn drop(&mut self) {
        print!("Dropping {}", self.name);
        if !self.nicknames.is_empty() {
            print!("  (AKA {})", self.nicknames.join(", "));
        }
        println!();
    }
}

struct Selector<T> {
    elements: Vec<T>,
    current: usize,
}

use std::ops::{Deref, DerefMut};

impl<T> Deref for Selector<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.elements[self.current]
    }
}

impl<T> DerefMut for Selector<T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.elements[self.current]
    }
}

use std::net::Ipv4Addr;

fn ping<A>(address: A) -> std::io::Result<bool>
where
    A: Into<Ipv4Addr>,
{
    let _ipv4_address = address.into();
    Ok(true)
}

fn main() {

    let mut a = Appellation {
        name: "Zues".to_string(),
        nicknames: vec![
            "cloud collector".to_string(),
            "kind of the gods".to_string(),
        ],
    };
    println!("Before Assignment");

    a = Appellation { name: "Hera".to_string(), nicknames: vec![] };

    println!("at end of block");


    // let boxed_lunch: RcBox<String> = RcBox {
    //     ref_count: 1,
    //     value: "lunch".to_string(),
    // };
    
    // use std::fmt::Display;
    // let boxed_displayable: &RcBox<dyn Display> = &boxed_lunch;

    let mut s = Selector {
        elements: vec!['x', 'y', 'z'],
        current: 2,
    };

    assert_eq!(*s, 'z');


    use std::collections::HashSet;

    let squares = [4,9,16,25,36,49,64];
    let (powers_of_two, impure): (HashSet<i32>, HashSet<i32>) = 
        squares.iter().partition(|&n| n & (n - 1) == 0);

    assert_eq!(powers_of_two.len(), 3);
    assert_eq!(impure.len(), 4);

    println!("{:?}", ping([66, 146, 219, 98]));

}
