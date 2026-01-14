// CML是语义时代的Markdown。
// 它的目标是让兼具人类可读和机器可运算特征的关系结构片段，成为**可大规模计算**、**任意传输**、**分布式存储**的语义中间层。

/**
本 SDK 代码采用 MIT 协议,遵循CML语言核心编解码语法规范。
*/
pub mod internal;

// 重新导出内部模块的类型，保持与 Go 版本一致的 API
pub use internal::{CmlElements, CmlFragments};

// 类型别名，保持与 Go 版本一致的命名
pub type CMLSingle = CmlElements;
pub type CMLDouble = CmlFragments;

/*
检查CML编码是否合法
 */
pub fn is_cml(encoded: &str) -> Result<(), Box<dyn std::error::Error>> {
    internal::is_cml(encoded)
}

/**
------------------------编码模式互换类方法--------------------------
*/

// CML2A 将cml编码，转换成a模式的cml编码
pub fn cml_to_a(encoded: &str) -> Result<String, Box<dyn std::error::Error>> {
    internal::cml_to_a(encoded)
}

// CML2C 将cml编码，转换成c模式的cml编码
pub fn cml_to_c(encoded: &str) -> Result<String, Box<dyn std::error::Error>> {
    internal::cml_to_c(encoded)
}

// CML2P 将cml编码，转换成p模式的cml编码
pub fn cml_to_p(encoded: &str) -> Result<String, Box<dyn std::error::Error>> {
    internal::cml_to_p(encoded)
}

// CML2Q 将cml编码，转换成q模式的cml编码
pub fn cml_to_q(encoded: &str) -> Result<String, Box<dyn std::error::Error>> {
    internal::cml_to_q(encoded)
}

/**
------------------------转换类方法--------------------------
*/

// CML2Elements 将CML字符串解析为类型抽象的单基元序列
pub fn cml_to_elements(encoded: &str) -> Result<CMLSingle, Box<dyn std::error::Error>> {
    internal::cml_to_elements(encoded)
}

// CML2Fragments 将CML字符串解析为基于类型分类的双基元序列
pub fn cml_to_fragments(encoded: &str) -> Result<CMLDouble, Box<dyn std::error::Error>> {
    internal::cml_to_fragments(encoded)
}

// 将cml编码转换成md反引号格式
pub fn to_markdown(encoded: &str) -> String {
    internal::to_markdown(encoded)
}

// 将反引号编码的md格式转换成基元序列
pub fn from_markdown(md: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    internal::from_markdown(md)
}

// New 手动构造CML双基元序列
pub fn new(arr: Vec<&str>) -> Result<CMLDouble, Box<dyn std::error::Error>> {
    let strings: Vec<String> = arr.into_iter().map(|s| s.to_string()).collect();
    internal::fragments_impl::new(strings)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::internal::fragments_impl::CmlFragmentsExt;

    #[test]
    fn test_basic_encoding() {
        let c_double = new(vec![
            "万有引力",
            ":",
            "牛顿",
            "+",
            "自然哲学的数学原理",
            "@",
            "1687 年",
        ])
        .unwrap();
        let cml_a = c_double.encode_a().unwrap();
        println!("CML-A: {}", cml_a);

        // 测试解码
        let decoded = cml_to_fragments(&cml_a).unwrap();
        assert_eq!(decoded.tokens, c_double.tokens);
        assert_eq!(decoded.relations, c_double.relations);
    }
}
