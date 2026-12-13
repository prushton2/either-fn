#[allow(unused_imports)]
use crate::{gen_either, use_either};

#[test]
fn add_i64_i32() {
    #[gen_either(T, i32, i64)]
    fn sum(a: T, b: T) -> T {
        a + b
    }

    assert_eq!(use_either!(sum, i32, (32_769, 32_769)), 65538);
    assert_eq!(use_either!(sum, i64, (2_147_483_647, 32_769)), 2147516416);
}

#[test]
fn append_to_vec() {
    #[gen_either(T, f64, i64)]
    fn append(v: &mut Vec<T>, e: T) {
        v.push(e);
    }

    let mut v_f64: Vec<f64> = vec![0.01, 1.23];
    use_either!(append, f64, (&mut v_f64, 6.7));

    assert_eq!(v_f64.len(), 3);

    let mut v_i64: Vec<i64> = vec![68, 42, 33];
    use_either!(append, i64, (&mut v_i64, 32));

    assert_eq!(v_i64.len(), 4);
}

#[test]
fn str() {
    #[gen_either(T, &str)]
    fn is_long(e: T) -> bool {
        e.len() >= 10
    }

    assert_eq!(use_either!(is_long, &str, ("short")), false);
}

#[test]
fn complex_type() {
    #[gen_either(T, Vec<i32>, Vec<i64>)]
    fn extend(v: &mut T, e: T) {
        v.extend(e);
    }

    let mut v_i32: Vec<i32> = vec![12, 23];
    use_either!(extend, Vec<i32>, (&mut v_i32, vec![222]));

    assert_eq!(v_i32.len(), 3);

    let mut v_i64: Vec<i64> = vec![12, 23, 2_147_483_999];
    use_either!(extend, Vec<i64>, (&mut v_i64, vec![222]));

    assert_eq!(v_i64.len(), 4);
}

#[test]
fn stack_types() {
    #[gen_either(T, i32, i64)]
    #[gen_either(U, i8, u8)]
    fn double_add(a: T, b: T, c: U, d: U) -> (T, U) {
        (a + b, c + d)
    }

    assert_eq!(
        use_either!(double_add, i32, u8, (255, 255, 100, 100)),
        (510, 200)
    );
}

#[test]
fn stack_into_types() {
    #[gen_either(T, i32, i64)]
    #[gen_either(U, Vec<T>, [T])]
    fn add_to_first(collection: &mut U, element: T) {
        collection[0] += element;
    }

    let mut vec: Vec<i32> = vec![12, 24];
    let mut arr: [i64; 2] = [48, 64];

    use_either!(add_to_first, i32, Vec<i32>, (&mut vec, 7));
    use_either!(add_to_first, i64, [i64], (&mut arr, 2));

    assert_eq!(vec[0], 19);
    assert_eq!(vec[1], 24);
    assert_eq!(arr[0], 50);
    assert_eq!(arr[1], 64);
}

#[test]
fn lifetimes() {
    #[gen_either(T, &'a String, &'static str)]
    fn return_longest<'a>(a: T, b: T) -> T {
        if a.len() > b.len() { a } else { b }
    }

    let long_str = "We are going to live forever!";
    let short_str = "I didn't say that!";

    let long = String::from(long_str);
    let short = String::from(short_str);

    assert!(use_either!(return_longest, &'a String, (&short, &long)) == &long);
    assert!(use_either!(return_longest, &'static str, (short_str, long_str)) == long_str);
}

#[test]
fn colliding_lifetimes() {
    // Look man coming up with examples that are actually used is hard okay
    #[gen_either(T, &'a String, &'static str)]
    fn append<'a>(a: &'a mut String, b: T) -> T {
        a.push(b.chars().next().unwrap_or(' '));
        b
    }
}

/// Old versions of this library dont differentiate between T as a type or a valid identifier. This test prevents that.
#[test]
#[allow(non_snake_case)]
fn variable_name_collision() {
    use std::num::Wrapping;

    #[gen_either(T, Wrapping<i32>, Wrapping<i64>)]
    fn sum(a: T, b: T) -> T {
        let T = a + b;
        T
    }

    assert_eq!(
        use_either!(sum, Wrapping<i32>, (Wrapping(i32::MAX), Wrapping(1))),
        Wrapping(i32::MIN)
    );
    assert_eq!(
        use_either!(sum, Wrapping<i64>, (Wrapping(2), Wrapping(3))),
        Wrapping(5)
    );
}

#[test]
/// Old versions of this library lowercase the entire function signature, turning I32 into i32. This test looks for that and throws a compile time error.
fn lowercase_collision() {
    type I32 = i64;

    #[gen_either(T, i32, I32)]
    fn sum(a: T, b: T) -> T {
        a + b
    }
}
