use super::decode::*;
use super::grammar::*;
/**
--- 二、基元和CML字符串互转 ---
*/
use base58::FromBase58;
use base64::{engine::general_purpose, Engine as _};

// CML2Elements 将CML字符串解析为基元序列
pub fn cml_to_elements(encoded: &str) -> Result<CmlElements, Box<dyn std::error::Error>> {
    //基础的长度和首字符检查
    super::cml::cml_base_check(encoded)?;

    let mode = encoded.chars().next().unwrap();
    let payload = &encoded[1..];
    let raw_payload: String;

    // 第一层整体解码：还原语义荷载
    match mode {
        MODE_A => {
            // 解码整体荷载
            let decoded = payload
                .from_base58()
                .map_err(|e| format!("base58整体解码失败: {:?}", e))?;
            raw_payload = String::from_utf8(decoded)?;
        }
        MODE_C | MODE_Q => {
            let decoded = general_purpose::URL_SAFE_NO_PAD
                .decode(payload)
                .map_err(|e| format!("base64URL整体解码失败: {}", e))?;
            raw_payload = String::from_utf8(decoded)?;
        }
        MODE_P => {
            //p模式是单层架构
            raw_payload = payload.to_string();
        }
        _ => return Err(format!("不支持的编码模式: {}", mode).into()),
    }
    //将实际的荷载解码成单序列
    parse_raw_payload_to_single(&raw_payload, mode)
}

// parseRawPayload 解析解密后的原始荷载字符串
fn parse_raw_payload_to_single(
    raw: &str,
    mode: char,
) -> Result<CmlElements, Box<dyn std::error::Error>> {
    let n = raw.len();
    if n == 0 {
        return Err("非法的空CML".into());
    }
    // 定义5个分隔符集合
    const SEPS: &str = "@.+: ";
    //关系符必然不出现在首位和尾位
    if SEPS.contains(raw.chars().next().unwrap()) {
        return Err(format!(
            "语法错误: CML禁止以关系符开头:'{}'",
            raw.chars().next().unwrap()
        )
        .into());
    }
    if SEPS.contains(raw.chars().last().unwrap()) {
        return Err(format!(
            "语法错误: CML禁止以关系符开头: '{}'",
            raw.chars().last().unwrap()
        )
        .into());
    }

    /*
    这里使用简易有限状态机解析分隔符和Token，按字节读取，不是字符哦。线性扫码比正则匹配性能远高
    1、对于 A 和 C 模式，Token 是全量编码过的
    2、对于 Q 和 P 模式，Token 可能是明文或带 ! 的编码文
    */
    let mut elements = CmlElements::new();
    let mut last_idx = 0;

    for (i, b) in raw.bytes().enumerate() {
        /*
        因为语法规定编码或原文token，不可以包含特殊字符，且多字节字符的每一段字节编码开头都是1
        所以只要出现分割符字节就一定是分隔符。
        */
        match b {
            b'@' | b'.' | b'+' | b':' | b' ' => {
                // 1. 提取 Token
                let token_part = &raw[last_idx..i];

                // --- 严格校验逻辑 ---
                if token_part.is_empty() {
                    return Err(format!("非法CML: 空token在字节位置处: {}", i).into());
                }
                // 正常解码Token
                let val = decode_token(token_part, mode)?;
                //将token加入基元序列
                elements.push(CmlElement {
                    element_type: CmlElementType::Token,
                    value: val,
                });

                // 2. 提取分隔符，假如基元序列
                elements.push(CmlElement {
                    element_type: CmlElementType::Separator,
                    value: (b as char).to_string(),
                });

                // 3. 更新扫描索引
                last_idx = i + 1;
            }
            _ => {
                // 继续扫描下一个字节
            }
        }
    }
    // 剩余的一个必然是Token
    let final_token = &raw[last_idx..];
    let val = decode_token(final_token, mode)?;
    //将token加入基元序列
    elements.push(CmlElement {
        element_type: CmlElementType::Token,
        value: val,
    });
    Ok(elements)
}
