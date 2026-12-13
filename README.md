# either

A rust macro allowing you to let a function take in multiple types. Read the documentation [here](https://prushton2.github.io/either-rs)

# Import
```toml
either = { git = "https://github.com/prushton2/either-rs", package = "either" }
```

# Demo
`either` comes with two macros: [gen_either] and [use_either].
An example of a function that uses both is below.

```
use either_fn::{gen_either, use_either};

#[gen_either(T, i32, i64)]
fn sum(a: T, b: T) -> T {
    a + b
}

assert_eq!(use_either!(sum, i32, (32_769, 32_769)), 65538);
assert_eq!(use_either!(sum, i64, (2_147_483_647, 32_769)), 2147516416);
```

[gen_either] generates two functions, `sumi32` and `sumi64`. [use_either] decides which function to use given the function name and the desired type. For reference, the macros expand to

```
fn sumi32(a: i32, b: i32) -> i32 {
    a + b
}
fn sumi64(a: i64, b: i64) -> i64 {
    a + b
}

assert_eq!(sumi32(32_769, 32_769), 65538);
assert_eq!(sumi64(2_147_483_647, 32_769), 2147516416);
```

This can also be done with references and lifetimes

```
use either_fn::{gen_either, use_either};

#[gen_either(T, &'a String, &'static str)]
fn return_longest<'a>(a: T, b: T) -> T {
    if a.len() > b.len() {
        a
    } else {
        b
    }
}

fn main() {
    let long_str = "We are going to live forever!";
    let short_str = "I didn't say that!";

    let long = String::from(long_str);
    let short = String::from(short_str);

    assert!(use_either!(return_longest, &'a String, (&short, &long)) == &long);
    assert!(use_either!(return_longest, &'static str, (short_str, long_str)) == long_str);
}
```

# Advanced Usage
## Complex Types and Custom Names
The crate also supports complex types like Vectors, any number of candidates, and using another symbol than T
```
use either_fn::{gen_either, use_either};

#[gen_either(SomeGoofyLongName, Vec<i64>, Vec<i32>, Vec<char>)]
fn concat(base: &mut SomeGoofyLongName, extension: SomeGoofyLongName) {
    base.extend(extension);
}

fn main() {
    let mut v: Vec<i64> = vec![12, 24, 35];
    let v2: Vec<i64> = vec![13, 31, 11];
    use_either!(concat, Vec<i64>, (&mut v, v2));
}

```
## Stacking
You can also stack multiple [gen_either]s on one function. For [use_either], specify the types in the same order you specified them in [gen_either], and separate them with a space.
```
use either_fn::{gen_either, use_either};

#[gen_either(T, i32, i64)]
#[gen_either(U, i8, u8)]
fn double_add(a: T, b: T, c: U, d: U) -> (T, U) {
    (a+b, c+d)
}

assert_eq!(use_either!(double_add, i32 u8, (255, 255, 100, 100)), (510, 200));
```
## Nesting
If you really want, you can nest a [gen_either] inside another [gen_either]
```
use either_fn::{gen_either, use_either};

#[gen_either(T, i32, i64)]
#[gen_either(U, Vec<T>, [T])]
fn add_to_first(collection: &mut U, element: T) {
    collection[0] += element;
}

fn main() {
    let mut vec: Vec<i32> = vec![12, 24];
    let mut arr: [i64; 2] = [48, 64];

    use_either!(add_to_first, i32 Vec<i32>, (&mut vec, 7));
    use_either!(add_to_first, i64 [i64], (&mut arr, 2));

    assert_eq!(vec[0], 19);
    assert_eq!(vec[1], 24);
    assert_eq!(arr[0], 50);
    assert_eq!(arr[1], 64);
}
```