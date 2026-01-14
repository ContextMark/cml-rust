/**
------------------语法规范-----------------------
*/

// 编码模式
pub const MODE_A: char = 'a'; // Double Base58
pub const MODE_C: char = 'c'; // Double Base64URL
pub const MODE_Q: char = 'q'; // Hybrid + Global Base64URL
pub const MODE_P: char = 'p'; // Hybrid Plaintext

//编码标识符，PQ模式专用
pub const ENCODED_EXCLAIM: &str = "!"; //混编转义符，标明这是一个被强制编码的非原文token

// 关系分隔符定义
pub const SEP_REMARK_AT: &str = "@"; // 补充关系
pub const SEP_LINE_DOT: &str = "."; // 线性递进
pub const SEP_SET_XX: &str = "+"; // 并列集合
pub const SEP_MAPPING: &str = ":"; // 映射关系
pub const SEP_COMBINE_SPACE: &str = " "; // 组合关系

/**
------------------实现规范-----------------------
提供两种中间结构实现：
1、基元类型抽象的单序列
2、基元类型分类双序列
由于CML有交替规律，使用双列表，比使用基元类型抽象性能更高，可以显著减少内存分配次数
但框架支持两种
*/

// 基元类型
#[derive(Debug, Clone, PartialEq)]
pub enum CmlElementType {
    Token,
    Separator,
}

//语义基元，构建单序列的单元
#[derive(Debug, Clone)]
pub struct CmlElement {
    pub element_type: CmlElementType,
    pub value: String,
}

/**
别名抽象
*/
pub type CmlElements = Vec<CmlElement>;

//语义基元集合，两类基元的双序列
#[derive(Debug, Clone)]
pub struct CmlFragments {
    pub tokens: Vec<String>,    // 所有的实体内容
    pub relations: Vec<String>, // 所有的关系符 (@, ., +, :, 空格)
}

impl CmlFragments {
    pub fn new() -> Self {
        Self {
            tokens: Vec::new(),
            relations: Vec::new(),
        }
    }
}

impl Default for CmlFragments {
    fn default() -> Self {
        Self::new()
    }
}
