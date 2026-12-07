use std::fmt::Debug;
use std::fs::File;
use std::io::{Result, Write};
use std::ops::{Add, Mul};

pub struct Sink;

impl Write for Sink {
    fn write(&mut self, buf: &[u8]) -> Result<usize> {
        Ok(buf.len())
    }

    fn flush(&mut self) -> Result<()> {
        Ok(())
    }
}

fn say_hello(out: &mut dyn Write) -> Result<()> {
    out.write(b"hello world\n")?;
    out.flush()
}

trait IsEmoji {
    fn is_emoji(&self) -> bool;
}

impl IsEmoji for char {
    fn is_emoji(&self) -> bool {
        true // TODO
    }
}

struct ReverseString {
    value: String,
}

impl Iterator for ReverseString {
    type Item = char;

    fn next(&mut self) -> Option<Self::Item> {
        self.value.pop()
    }
}

fn dump<I>(iter: I)
where
    I: Iterator,
    I::Item: Debug,
{
    for element in iter {
        println!("{:?}", element);
    }
}

#[derive(Debug)]
struct Point {
    x: u32,
    y: u32,
}

impl Mul<Self> for Point {
    type Output = Point;

    fn mul(self, rhs: Self) -> Self::Output {
        Point {
            x: self.x * rhs.x,
            y: self.y * rhs.y,
        }
    }
}

fn dot<N>(v1: &[N], v2: &[N]) -> std::result::Result<N, &'static str>
where
    N: Add<Output = N> + Mul<Output = N> + Default + Copy,
{
    if v1.len() != v2.len() {
       return Err("lengths not equal");
    }
    let mut total = N::default();
    for i in 0..v1.len() {
        total = total + v1[i] * v2[i];
    }
    Ok(total)
}

fn main() -> Result<()> {
    let mut out = Sink;
    out.write_all(b"Hello world\n")?;

    let mut local_file = File::create("hello.txt")?;
    say_hello(&mut local_file)?;

    let mut bytes = vec![];
    say_hello(&mut bytes)?;
    assert_eq!(bytes, b"hello world\n");
    assert_eq!('a'.is_emoji(), true);

    let reversed = ReverseString {
        value: "hello".to_string(),
    };

    for c in reversed {
        print!("{c}");
    }
    print!("\n");

    let numbers: Vec<u32> = vec![10, 200, 10];

    dump(numbers.iter());

    let p1 = Point { x: 10, y: 5 };
    let p2 = Point { x: 3, y: 8 };

    let p3 = p1 * p2;

    println!("{:?}", p3);

    Ok(())
}

#[test]
fn test_dot() {
    assert_eq!(dot(&[1,2,3,4], &[1,1,1,1]), Ok(10));
    assert_eq!(dot(&[1,2,3,4], &[1,1]), Err("lengths not equal"));
}
