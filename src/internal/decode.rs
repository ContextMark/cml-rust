use super::grammar::*;
/**
--- 二、基元和CML字符串互转 ---
*/
use base58::FromBase58;
use base64::{engine::general_purpose, Engine as _};

// 上层整体解码,返回编码模式和有效荷载
pub fn decode_payload(encoded: &str) -> Result<(char, String), Box<dyn std::error::Error>> {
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
    //第二层荷载解码
    Ok((mode, raw_payload))
}

// token级解码原文
pub fn decode_token(raw_token: &str, mode: char) -> Result<String, Box<dyn std::error::Error>> {
    match mode {
        MODE_A => {
            // 直接解码原文
            let decoded = raw_token
                .from_base58()
                .map_err(|e| format!("base58解码token原文失败: {:?}", e))?;
            Ok(String::from_utf8(decoded)?)
        }
        MODE_C => {
            // 语言强制要求原文编码是不能带有等号的原始格式，不需要适配=！
            let decoded = general_purpose::URL_SAFE_NO_PAD
                .decode(raw_token)
                .map_err(|e| format!("base64URL解码token原文失败: {}", e))?;
            Ok(String::from_utf8(decoded)?)
        }
        MODE_Q | MODE_P => {
            // 检查是否有混编转义符 '!'，有则切除，进行解码
            if raw_token.ends_with('!') {
                let before = &raw_token[..raw_token.len() - 1];
                // 只有不带 '!' 的原荷载部分才进行 Base64 解码
                let decoded = general_purpose::URL_SAFE_NO_PAD
                    .decode(before)
                    .map_err(|e| {
                        format!("base64URL解码混编token原文失败 [{}]: {}", raw_token, e)
                    })?;
                Ok(String::from_utf8(decoded)?)
            } else {
                // 是明文就直接返回
                Ok(raw_token.to_string())
            }
        }
        _ => Ok(raw_token.to_string()),
    }
}
