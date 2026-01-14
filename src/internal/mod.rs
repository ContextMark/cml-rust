// 内部模块重新导出
pub mod cml;
pub mod decode;
pub mod elements;
pub mod elements_impl;
pub mod fragments;
pub mod fragments_impl;
pub mod grammar;
pub mod markdown;

// 重新导出功能
pub use cml::*;
pub use elements::cml_to_elements;
pub use elements_impl::CmlElementsExt;
pub use fragments::cml_to_fragments;
pub use fragments_impl::{new, CmlFragmentsExt};
pub use grammar::{
    CmlElement, CmlElementType, CmlElements, CmlFragments, MODE_A, MODE_C, MODE_P, MODE_Q,
    SEP_COMBINE_SPACE, SEP_LINE_DOT, SEP_MAPPING, SEP_REMARK_AT, SEP_SET_XX,
};
pub use markdown::{from_markdown, to_markdown};
