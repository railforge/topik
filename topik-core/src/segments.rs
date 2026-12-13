use std::borrow::Cow;
use std::marker::PhantomData;

use crate::TopikError;

pub trait Segment: Sized {
    fn render(&self) -> Cow<'_, str>;

    fn parse(s: &str) -> Result<Self, TopikError>;
}

macro_rules! impl_segment_for_number {
    ($($ty:ty),+ $(,)?) => {
        $(
            impl Segment for $ty {
                fn render(&self) -> Cow<'_, str> {
                    Cow::Owned(self.to_string())
                }

                fn parse(s: &str) -> Result<Self, TopikError> {
                    s.parse().map_err(|_| TopikError::ParseError {
                        topic: s.to_string(),
                        reason: format!("expected {}, got '{}'", stringify!($ty), s),
                    })
                }
            }
        )+
    };
}

impl_segment_for_number!(
    u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, isize
);

impl Segment for String {
    fn render(&self) -> Cow<'_, str> {
        Cow::Borrowed(self.as_str())
    }

    fn parse(s: &str) -> Result<Self, TopikError> {
        Ok(s.to_string())
    }
}

pub trait BoolRepr {
    const TRUE: &'static str;
    const FALSE: &'static str;
}

pub struct BoolSegment<R: BoolRepr>(bool, PhantomData<R>);

impl<R: BoolRepr> BoolSegment<R> {
    pub fn as_bool(&self) -> bool {
        self.0
    }
}

impl<R: BoolRepr> From<bool> for BoolSegment<R> {
    fn from(b: bool) -> Self {
        BoolSegment(b, PhantomData)
    }
}

impl<R: BoolRepr> std::fmt::Debug for BoolSegment<R> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BoolSegment").field(&self.0).finish()
    }
}

impl<R: BoolRepr> Clone for BoolSegment<R> {
    fn clone(&self) -> Self {
        BoolSegment(self.0, PhantomData)
    }
}

impl<R: BoolRepr> Segment for BoolSegment<R> {
    fn render(&self) -> Cow<'_, str> {
        if self.0 {
            Cow::Borrowed(R::TRUE)
        } else {
            Cow::Borrowed(R::FALSE)
        }
    }

    fn parse(s: &str) -> Result<Self, TopikError> {
        if s == R::TRUE {
            Ok(BoolSegment(true, PhantomData))
        } else if s == R::FALSE {
            Ok(BoolSegment(false, PhantomData))
        } else {
            Err(TopikError::ParseError {
                topic: s.to_string(),
                reason: format!("expected '{}' or '{}', got '{}'", R::TRUE, R::FALSE, s),
            })
        }
    }
}

pub struct TrueFalse;
impl BoolRepr for TrueFalse {
    const TRUE: &'static str = "true";
    const FALSE: &'static str = "false";
}

pub struct OneZero;
impl BoolRepr for OneZero {
    const TRUE: &'static str = "1";
    const FALSE: &'static str = "0";
}

pub struct YesNo;
impl BoolRepr for YesNo {
    const TRUE: &'static str = "yes";
    const FALSE: &'static str = "no";
}

pub struct OnOff;
impl BoolRepr for OnOff {
    const TRUE: &'static str = "on";
    const FALSE: &'static str = "off";
}

#[cfg(feature = "uuid")]
impl Segment for uuid::Uuid {
    fn render(&self) -> Cow<'_, str> {
        Cow::Owned(self.to_string())
    }

    fn parse(s: &str) -> Result<Self, TopikError> {
        uuid::Uuid::parse_str(s).map_err(|e| TopikError::ParseError {
            topic: s.to_string(),
            reason: format!("expected UUID, got '{}': {}", s, e),
        })
    }
}
