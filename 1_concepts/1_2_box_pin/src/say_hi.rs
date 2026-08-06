use std::fmt::Debug;
use std::io;
use std::io::Write;
use std::pin::Pin;
use std::rc::Rc;
use crate::SayHi;

pub(crate) trait SayHiInternal {
    fn say_hi_to<W: Write>(self: Pin<&Self>, writer: &mut W) -> io::Result<()>;
}

impl<T: SayHiInternal + Debug> SayHi for T {
    fn say_hi(self: Pin<&Self>) {
        let _ = self.say_hi_to(&mut io::stdout());
    }
}

/// 1. Implement the ✅ `SayHi` and `MutMeSomehow` traits **for the following types**:
/// `Box<T>`, `Rc<T>`, `Vec<T>`, `String`, `&[u8]`, `T`
/// Solution, impl for: ✅ `Box<T>`, ✅ `Rc<T>`, ✅ `Vec<T>`, ✅ `String`, ✅ `&[u8]`, ❌ `T`
/// ❌ `T` -> conflicts with all other implements for `Box<T>`, `Rc<T>`, `Vec<T>`, `String`, and `&[u8]`
/// solution that I came up with is to wrap it into separate type:
/// ```
/// pub struct DisplayWrapper<T>(pub T);
/// ```
/// also implemented it in pure form in workspace task_1_2_box_pin_t
///
impl<T: Debug> SayHiInternal for Box<T> {
    fn say_hi_to<W: Write>(self: Pin<&Self>, writer: &mut W) -> io::Result<()> {
        let t: &T = self.get_ref();
        writeln!(writer, "hi from Box<T>, T inside {:?}", t)
    }
}

impl<T: Debug> SayHiInternal for Rc<T> {
    fn say_hi_to<W: Write>(self: Pin<&Self>, writer: &mut W) -> io::Result<()> {
        let t: &T = self.get_ref();
        writeln!(writer, "hi from Rc<T>, T inside {:?}", t)
    }
}

impl<T: Debug> SayHiInternal for Vec<T> {
    fn say_hi_to<W: Write>(self: Pin<&Self>, writer: &mut W) -> io::Result<()> {
        let t: &Vec<T> = self.get_ref();
        writeln!(writer, "hi from Vec<T>, elements {:?}", t)
    }
}

impl SayHiInternal for String {
    fn say_hi_to<W: Write>(self: Pin<&Self>, writer: &mut W) -> io::Result<()> {
        let t: &String = self.get_ref();
        writeln!(writer, "hi from String, {:?}", t)
    }
}

impl<T: Debug> SayHiInternal for &[T] {
    fn say_hi_to<W: Write>(self: Pin<&Self>, writer: &mut W) -> io::Result<()> {
        let t: &[T] = self.get_ref();
        writeln!(writer, "hi from &[T], {:?}", t)
    }
}

pub struct DisplayWrapper<T>(pub T);

impl<T: Debug> SayHiInternal for DisplayWrapper<T> {
    fn say_hi_to<W: Write>(self: Pin<&Self>, writer: &mut W) -> io::Result<()> {
        let t = &self.get_ref().0;
        writeln!(writer, "hi from DisplayWrapper<T>, {:?}", t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_say_hi_for_box_t() {
        let mut buffer = Vec::new();
        let b = Box::new("hello world");

        Pin::new(&b).say_hi_to(&mut buffer).unwrap();

        let output = String::from_utf8(buffer).expect("Invalid UTF-8");
        assert_eq!(output, "hi from Box<T>, T inside \"hello world\"\n");
    }

    #[test]
    fn test_say_hi_for_rc_t() {
        let mut buffer = Vec::new();
        let a = Rc::new(vec![1,2,3]);

        Pin::new(&a).say_hi_to(&mut buffer).unwrap();

        let output = String::from_utf8(buffer).expect("Invalid UTF-8");
        assert_eq!(output, "hi from Rc<T>, T inside [1, 2, 3]\n");
    }

    #[test]
    fn test_say_hi_for_vec_t() {
        let mut buffer = Vec::new();
        let a = vec![1,2,3];

        Pin::new(&a).say_hi_to(&mut buffer).unwrap();

        let output = String::from_utf8(buffer).expect("Invalid UTF-8");
        assert_eq!(output, "hi from Vec<T>, elements [1, 2, 3]\n");
    }

    #[test]
    fn test_say_hi_for_string() {
        let mut buffer = Vec::new();
        let st = "abc".to_string();

        Pin::new(&st).say_hi_to(&mut buffer).unwrap();

        let output = String::from_utf8(buffer).expect("Invalid UTF-8");
        assert_eq!(output, "hi from String, \"abc\"\n");
    }

    #[test]
    fn test_say_hi_for_slice_t() {
        let mut buffer = Vec::new();
        let st: &[u8] = "abc".as_bytes();

        Pin::new(&st).say_hi_to(&mut buffer).unwrap();

        let output = String::from_utf8(buffer).expect("Invalid UTF-8");
        assert_eq!(output, "hi from &[T], [97, 98, 99]\n");
    }

    #[test]
    fn test_say_hi_for_display_wrapper_t() {
        let mut buffer = Vec::new();
        let answer_to = DisplayWrapper(42);

        Pin::new(&answer_to).say_hi_to(&mut buffer).unwrap();

        let output = String::from_utf8(buffer).expect("Invalid UTF-8");
        assert_eq!(output, "hi from DisplayWrapper<T>, 42\n");
    }
}