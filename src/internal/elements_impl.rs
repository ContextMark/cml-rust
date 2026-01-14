use super::grammar::*;
use base58::ToBase58;
use base64::{engine::general_purpose, Engine as _};

/**
--- 一、基元序列检查和编码 ---
由于Go语言限制，[]*CmlElement 不能直接作为类型接收者挂载方法
所以需要别名抽象来实现
*/

pub trait CmlElementsExt {
    /**
    --- 序列检查方法 ---
    */

    // 检查 CML 基元序列的奇偶交替特征是否合法
    fn is_valid(&self) -> Result<(), Box<dyn std::error::Error>>;

    /**
    ------------------------编码类方法--------------------------
    */

    // EncodeA 编码成 a 模式，双层base58，字符集普适性最好，但性能不利于大规模场景
    fn encode_a(&self) -> Result<String, Box<dyn std::error::Error>>;

    // EncodeC 编码成 c 模式（高性能 base64）
    fn encode_c(&self) -> Result<String, Box<dyn std::error::Error>>;

    // EncodeP 编码成 p 模式（单层明文混编，最小熵增）
    fn encode_p(&self) -> Result<String, Box<dyn std::error::Error>>;

    // EncodeQ 编码成 q 模式（双层混编，在不可读的前提上，提供最小熵增）
    fn encode_q(&self) -> Result<String, Box<dyn std::error::Error>>;

    // BuildMixedPayload 构建混合荷载用于P/Q编码
    fn build_mixed_payload(&self) -> String;
}

impl CmlElementsExt for CmlElements {
    /**
    --- 序列检查方法 ---
    */

    // 检查 CML 基元序列的奇偶交替特征是否合法
    fn is_valid(&self) -> Result<(), Box<dyn std::error::Error>> {
        if self.is_empty() {
            return Err("CML基元序列不应为空".into());
        }
        if self.len() % 2 == 0 {
            return Err("CML基元序列组成数一定是奇数!".into());
        }
        // CML物理优势：Token与分隔符严格交替
        for (i, el) in self.iter().enumerate() {
            let expected = CmlElementType::Token;
            if i % 2 != 0 {
                let expected_sep = CmlElementType::Separator;
                if el.element_type != expected_sep {
                    return Err(format!(
                        "序列错误在索引 {}: 不是期望的基元类型 {:?}",
                        i, expected_sep
                    )
                    .into());
                }
            } else if el.element_type != expected {
                return Err(
                    format!("序列错误在索引 {}: 不是期望的基元类型 {:?}", i, expected).into(),
                );
            }
        }
        Ok(())
    }

    /**
    ------------------------编码类方法--------------------------
    */

    // EncodeA 编码成 a 模式，双层base58，字符集普适性最好，但性能不利于大规模场景
    fn encode_a(&self) -> Result<String, Box<dyn std::error::Error>> {
        if self.is_empty() {
            return Err("CML基元序列不应为空".into());
        }

        let mut sb = String::new(); // 使用自动扩容的切片来避免循环分配，提升性能
        for el in self {
            if el.element_type == CmlElementType::Token {
                // token级编码
                sb.push_str(&el.value.as_bytes().to_base58());
            } else {
                sb.push_str(&el.value);
            }
        }
        // 整体编码
        let payload = sb.as_bytes().to_base58();
        Ok(format!("a{}", payload))
    }

    // EncodeC 编码成 c 模式（高性能 base64）
    fn encode_c(&self) -> Result<String, Box<dyn std::error::Error>> {
        if self.is_empty() {
            return Err("CML基元序列不应为空".into());
        }

        let mut sb = String::new();
        for el in self {
            if el.element_type == CmlElementType::Token {
                sb.push_str(&general_purpose::URL_SAFE_NO_PAD.encode(el.value.as_bytes()));
            } else {
                sb.push_str(&el.value);
            }
        }
        Ok(format!(
            "c{}",
            general_purpose::URL_SAFE_NO_PAD.encode(sb.as_bytes())
        ))
    }

    // EncodeP 编码成 p 模式（单层明文混编，最小熵增）
    fn encode_p(&self) -> Result<String, Box<dyn std::error::Error>> {
        if self.is_empty() {
            return Err("CML基元序列不应为空".into());
        }
        Ok(format!("p{}", self.build_mixed_payload()))
    }

    // EncodeQ 编码成 q 模式（双层混编，在不可读的前提上，提供最小熵增）
    fn encode_q(&self) -> Result<String, Box<dyn std::error::Error>> {
        if self.is_empty() {
            return Err("CML基元序列不应为空".into());
        }
        let payload = self.build_mixed_payload();
        Ok(format!(
            "q{}",
            general_purpose::URL_SAFE_NO_PAD.encode(payload.as_bytes())
        ))
    }

    /*
    *
    --- 通用混编逻辑（PQ模式共用） ---
    */
    fn build_mixed_payload(&self) -> String {
        let mut sb = String::new();
        for el in self {
            /*
            检查每一个基元:
            1、如果是token类，就要检查是否包含需要规避的保留字符集：5关系符+编码转义符
            2、如果是关系符，直接追加
            */
            if el.element_type == CmlElementType::Token {
                // 调用独立函数处理单个 token，决定是采用原值还是编码
                sb.push_str(&process_token(&el.value));
            } else {
                sb.push_str(&el.value);
            }
        }
        sb
    }
}

/*
*
检查单个Token 是否包含关系符，需要编码:
1、range遍历的是 rune（字节级的Unicode码点），而不是字符
2、对于纯 ASCII（0~127）的保留字符，rune 值就是 byte 值，可以直接比较，这样性能最高
需要编码规避的保留字符集（"@.+: !"）：5关系符+编码转义符！
*/
fn process_token(token: &str) -> String {
    for b in token.bytes() {
        // 字节遍历
        //单引号表示rune类型，不能用双引号哦
        if b == b'@' || b == b'.' || b == b'+' || b == b':' || b == b' ' || b == b'!' {
            // 对包含敏感字符的 Token 进行编码，并追加 '!' 标记
            return format!(
                "{}!",
                general_purpose::URL_SAFE_NO_PAD.encode(token.as_bytes())
            );
        }
    }
    // 不需要编码，直接返回原 token
    token.to_string()
}
