use std::collections::BTreeSet;
use std::iter;
use std::str::FromStr;

fn collatz_iterations(n: u64) -> u64 {
    let next = |n| match n {
        1 => None,
        n if n % 2 == 0 => Some(n / 2),
        n => Some(3 * n + 1),
    };

    iter::successors(next(n), |&n| next(n))
        .count() as u64
}

fn fibonacci() -> impl Iterator<Item = usize> {
    let mut state = (0, 1);
    std::iter::from_fn(move || {
        state = (state.1, state.0 + state.1);
        Some(state.0)
    })
}

struct ZipLongest<A, B> {
    a: A,
    b: B,
}

impl<A, B> Iterator for ZipLongest<A, B>
where
    A: Iterator,
    B: Iterator,
{
    type Item = (Option<A::Item>, Option<B::Item>);

    fn next(&mut self) -> Option<Self::Item> {
        match (self.a.next(), self.b.next()) {
            (None, None) => None,
            pair => Some(pair)
        }
    }
}


fn main() {
    let mut favorites = BTreeSet::new();

    favorites.insert("Lucy in the Sky With Diamonds".to_string());
    favorites.insert("Hello World!".to_string());

    let mut it = favorites.into_iter();

    assert_eq!(it.next(), Some("Hello World!".to_string()));
    assert_eq!(it.next(), Some("Lucy in the Sky With Diamonds".to_string()));
    assert_eq!(it.next(), None);

    let lengths: Vec<f64> = 
        iter::from_fn(|| {
            Some((rand::random::<f64>() - rand::random::<f64>()).abs())
        })
        .take(1000)
        .collect();

    println!("Hello, world!");

    let text = "    ponies   \n giraffes\niguanns  \nsquid";
    let v: Vec<&str> = text
        .lines()
        .map(str::trim)
        .collect();

    println!("{:?}", v);

    let text = "1\nfrond .25 289\n3.1415 estuary\n";
    for number in text
        .split_whitespace()
        .filter_map(|w| f64::from_str(w).ok())
    {
        println!("{number:4.2}");
    }

    let pairs = ZipLongest {
        a: [1, 2, 3].into_iter(),
        b: ['a', 'b'].into_iter(),
    };

    for pair in pairs {
        println!("{pair:?}");
    }

}
