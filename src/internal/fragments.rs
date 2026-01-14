/**
--- 二、基元和CML字符串互转 ---
*/
use super::decode::*;
use super::grammar::*;

// CML2Elements 将编码后的CML字符串解析为基元序列
pub fn cml_to_fragments(encoded: &str) -> Result<CmlFragments, Box<dyn std::error::Error>> {
    let (mode, raw_payload) = decode_payload(encoded)?;
    parse_raw_payload_to_double(&raw_payload, mode)
}

// 解析解密后的原始荷载字符串，转换成两类基元的双序列
fn parse_raw_payload_to_double(
    raw: &str,
    mode: char,
) -> Result<CmlFragments, Box<dyn std::error::Error>> {
    let n = raw.len();
    if n == 0 {
        return Err("非法的空CML".into());
    }
    // 定义5个分隔符集合
    const SEPS: &str = "@.+: ";
    /*
    关系符必然不出现在首位和尾位
    - 不允许 @@
    - 不允许 A@
    - 不允许 @B
    - 不允许 A..@@..B
    */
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
    let mut fragments = CmlFragments::new();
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
                fragments.tokens.push(val);

                // 2. 提取分隔符，假如基元序列
                fragments.relations.push((b as char).to_string());

                // 3. 更新扫描索引
                last_idx = i + 1;
            }
            _ => {
                // 继续扫描下一个字节
            }
        }
    }
    /*
    剩余的一个必然是不包含关系符的Token，可能包含转义叹号
    由于前置校验过首尾必然不是分隔符，所以最后的token也必然不是空串
    */
    let final_token = &raw[last_idx..];
    //具体解码见分晓
    let val = decode_token(final_token, mode)?;
    //将最后一个token加入基元序列
    fragments.tokens.push(val);
    Ok(fragments)
}
