use std::cmp::Ordering;


#[derive(Debug, PartialEq)]
enum HttpStatus {
    Ok = 200,
    NotModified = 304,
    NotFound = 404,
}

fn http_status_from_u32(n: u32) -> Option<HttpStatus> {
    match n {
        200 => Some(HttpStatus::Ok),
        304 => Some(HttpStatus::NotModified),
        404 => Some(HttpStatus::NotFound),
        _ => None
    }
}

fn compare(n: i32, m: i32) -> Ordering {
    if n < m {
        Ordering::Less
    } else if n > m {
        Ordering::Greater
    } else {
        Ordering::Equal
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum TimeUnit {
    Seconds, Minutes, Hours, Days, Months, Years
}

impl TimeUnit {
    fn plural(self) -> &'static str {
        match self {
            TimeUnit::Seconds => "seconds",
            TimeUnit::Minutes => "minutes",
            TimeUnit::Hours => "hours",
            TimeUnit::Days => "days",
            TimeUnit::Months => "months",
            TimeUnit::Years => "years",
        }
    }

    fn singular(self) -> &'static str {
        self.plural().trim_end_matches('s')
    }
}

type OpenFlags = u32;

const READ: OpenFlags = 1 << 0;
const WRITE: OpenFlags = 1 << 1;
const CREATE: OpenFlags = 1 << 2;

enum BinaryTree<T> {
    Empty,
    NonEmpty(Box<TreeNode<T>>),
}

struct TreeNode<T> {
    element: T,
    left: BinaryTree<T>,
    right: BinaryTree<T>
}

impl<T: Ord> BinaryTree<T> {
    fn add(&mut self, value: T) {
        let mut place = self;
        while let BinaryTree::NonEmpty(node) = place {
            if value <= node.element {
                place = &mut node.left;
            } else {
                place = &mut node.right;
            }
        }
        *place = BinaryTree::NonEmpty(Box::new(TreeNode {
            element: value,
            left: BinaryTree::Empty,
            right: BinaryTree::Empty,
        }));
    }
}

fn main() {
    let flags = WRITE | CREATE | READ;

    let jupiter_tree = BinaryTree::NonEmpty(Box::new(TreeNode {
        element: "Jupiter",
        left: BinaryTree::Empty,
        right: BinaryTree::Empty, 
    }));

    compare(10, 12);
    assert_eq!(size_of::<HttpStatus>(), 2);
    assert_eq!(http_status_from_u32(200), Some(HttpStatus::Ok));
    assert_eq!(http_status_from_u32(300), None);
    println!("{}", TimeUnit::Seconds.plural());
    println!("{}", TimeUnit::Seconds.singular());
    println!("Hello, world!");
    println!("flags: {flags}");
}
