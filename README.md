# Rustt passgen 

## Table of Content

- [Rustt passgen](#rustt-passgen)
  - [Table of Content](#table-of-content)
  - [Motivation](#motivation)
  - [Project Preparation](#project-preparation)
  - [Source Code Analysis](#source-code-analysis)
    - [```main.rs```](#mainrs)
    - [```Cargo.toml```](#cargotoml)
  - [Test](#test)
- [END](#end)


---
## Motivation

I recently downgraded the macOS on my laptop, as the hardware is too old, 
and could not drive the latest versions of macOS. 

A few tools that I used to use on the newer versions of macOS would
not work any more. One of them is passgen, a safari-like password generator
(5-5-5 characters password, easy to read), written by Java. 

Recent Java runtimes required to run the code are not compatible with 
my Ventura macbook, therefore I cannot run passgen executable any more. 

Therefore I have to rewrite it with Rust, that still runs on Ventura. 

---
## Project Preparation

I used to create a Rust project by executing 

```sh
$ cargo new [project name]
```

This does not fit well when we already have a git repository for the project, 
and pull it locally, because ```cargo new ``` initializes (=clean up)
an existing directory.

In such cases, we will do
```sh
$ cargo init .
```
and cargo creates ```Cargo.toml``` just the same without cleaning up 
the contents of the project root. 

The **final** directory structure will look like the following. 
```sh
$ tree . -L 3
.
├── Cargo.lock
├── Cargo.toml
├── LICENSE
├── README.md
├── src
│   └── main.rs
└── target
    ├── CACHEDIR.TAG
    ├── debug
    │   ├── build
    │   ├── deps
    │   ├── examples
    │   ├── incremental
    │   ├── passgen
    │   └── passgen.d
    └── release
        ├── build
        ├── deps
        ├── examples
        ├── incremental
        ├── passgen
        └── passgen.d
```


---
## Source Code Analysis

### ```main.rs```

```rs main.go
use rand::distributions::Uniform;
use rand::{thread_rng, Rng};
use std::env;

// make sure to remove
// 1, l, I
// 0, o, O

const CHARSET: &str = concat!(
    "abcdefghijkmnpqrstuvwxyz",
    "ABCDEFGHJKLMNPQRSTUVWXYZ",
    "23456789", 
);

fn main() {

    
    // default length of the password.
    //'usize' is a specially reserved data type
    // used to keep a length of something

    let mut length: usize = 20;
    
    // if there is a command line argument parse it 
    // and use the value as length

if let Some(arg1) = env::args().nth(1){
        length = arg1.parse().unwrap_or_else(|_| {
            eprintln!("Usage: passgen [length]");
            std::process::exit(1);
            
        });
    }

    let pw = generate_safari_like(length);
    println!("{}", pw);

}


fn generate_safari_like(total_len: usize) -> String {

    let mut rng = thread_rng();
    let dist = Uniform::from(0..CHARSET.len());
    let group_size = 5;
    
    let mut result = String::new();
    let mut remaining = total_len;
    let mut first = true;


    while remaining > 0 {
        if !first {
            result.push('-');
        }
        first = false;

        let this_group = remaining.min(group_size);

        for _ in 0..this_group {
            let idx = rng.sample(&dist);
            result.push(CHARSET.as_bytes()[idx] as char);

        }

        remaining -= this_group;

    }

    result
}

```

To pick up a few complicated parts,

```rust
if let Some(arg1) = env::args().nth(1){
        length = arg1.parse().unwrap_or_else(|_| {
...
        })
}
...
```        

This would be understandable as

```sh
if Some(arg1) {
  ...    
}
```

```args()``` is a function in ```env``` modules. 

args() is an iterator, and args().nth(1) returns 
the second commandline argument (the first one is nth(0), and 
the name of the comman itself), and its type is 'Option'. 

'Option' type of Rust has two variants.

- Some<T>
- None
 
```sh
if Some(arg1) {
  ...    
}
```

means, 

1. If the expression matches the pattern Some(arg1), not 'None', 
2. bind the inner value to arg1, and 
3. execute the block {}.

If the values is 'None', the block will be skipped. 

One more thing, 

```rust
        length = arg1.parse().unwrap_or_else(|_| {
        })

```        

This line has a form of 

```sh
 arg1.parse().unwrap_or_else(|_| {})
 ```

The return value of arg1.pars() is 'Result', which 
has two variant, 

- Ok<T>
- Err<E>

The line designates, in case the return value is 'Ok', 
unwrap 'T' out of 'Ok<T>' and give it back to length. 
If the return value is Err<E>,  throw it away, and execute
the block inside {}. 

If we wrote 
```rust
        length = arg1.parse().unwrap_or_else(|err| {
        })
```        

instead of '|_|', we can refer the content of the error 
as 'err' in the following blocks. 


----
### ```Cargo.toml```

```toml
[package]
name = "rust-passgen-r4"
version = "0.1.0"
edition = "2024"

[dependencies]
rand = "0.8"

[[bin]]
name = "passgen"
path = "src/main.rs"
```

Note, in case the name of the executable binary and the package name 
(= project root directory name) differ, one can add ```[[bin]]```
to explicitly specify the binary name, here 'passgen`.

Then, execute

```sh
$ cargo build --release
```

at the project root. 

During the development, it is faster to execute

```sh
$ cargo run
```

to check the error messages. 


By default the executable binary will be created under the directory
```./target/release/```. 

If we would like the binary to be accessible without adding 
a new path in ~/.zshrc, we could do

```sh
$ cargo install --path .
```

which installs the binary at ```~/.carbo/bin```. 
```~/.carbo/bin``` is usually already in ```$PATH```, 
if you use cargo now. 


---
## Test

Is the path correct?

```sh
$ which passgen
/Users/meg/.cargo/bin/passgen
```

Can create a password?
```sh
$ passgen
345Oz-q6xi8-53o4J-WSyvZ
```

A longer one? 

```sh
$ passgen 25
sU5yX-CDtdk-08ugQ-rNBBR-NpWVz
```

Other possible glitches? 

```sh
$ passgen 23
KU6Qn-9i8CX-2uYyf-n4he6-eV6

$ passgen 3
NZg

$ passgen 0

$ passgen -1
Usage: passgen [length]

```
All right.

---
# END
---