use std::io;

enum NetworkLoadingState {
  Loading,
  Failed(u32),
  Success(String)
}


struct NetworkError;

struct NetworkStateError;

fn read_from_network() -> Result<(), NetworkError> {
  Ok(())
}

fn load_network_state() ->  Result<(), NetworkStateError> {
  read_from_network()?;
  Ok(())
}

impl From<NetworkError> for NetworkStateError {
  fn from(_value: NetworkError) -> Self {
    NetworkStateError
  }
}

fn main() {
    let s = vec!["udon".to_string(), "ramen".to_string(), "soba".to_string()];
    let t = s;
    let u = s;
}
