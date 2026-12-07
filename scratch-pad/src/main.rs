enum NetworkLoadingState {
  Loading,
  Failed(u32),
  Success(String)
}

fn main() {
    let s = vec!["udon".to_string(), "ramen".to_string(), "soba".to_string()];
    let t = s;
    let u = s;
}
