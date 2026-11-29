default: build

build:
  cargo build 

run *ARGS:
  cargo run -- {{ARGS}}

clean:
  cargo clean

