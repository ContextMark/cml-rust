/**
--- 一、CML不同模式之间，端到端的编解码互转 ---
*/
use super::fragments::cml_to_fragments;

/*
*  检查CML编码是否合法
 */
pub fn is_cml(encoded: &str) -> Result<(), Box<dyn std::error::Error>> {
    // 进一步检查是否可以正常两层解码成基元序列
    cml_to_fragments(encoded)?;
    // 最后检查基元是否合法
    Ok(())
}

/*
*
-----------------简单验证字符串是否为合法的CML编码格式---------------
*/
pub fn cml_base_check(encoded: &str) -> Result<(), Box<dyn std::error::Error>> {
    // 长度
    if encoded.len() < 2 {
        return Err("CML长度非法".into());
    }
    // 模式标识
    let mode = encoded.chars().next().unwrap();
    if mode != 'a' && mode != 'c' && mode != 'q' && mode != 'p' {
        return Err(format!("不支持的CML编码模式: {}", mode).into());
    }
    Ok(())
}

/**
------------------------编码类方法--------------------------
*/

// 将cml编码，转换成a模式的cml
pub fn cml_to_a(encoded: &str) -> Result<String, Box<dyn std::error::Error>> {
    //先解析出基元序列，内部会检查
    let fragments = cml_to_fragments(encoded)?; //性能更高
    use super::fragments_impl::CmlFragmentsExt;
    fragments.encode_a()
}

// 将cml编码，转换成c模式的cml
pub fn cml_to_c(encoded: &str) -> Result<String, Box<dyn std::error::Error>> {
    let fragments = cml_to_fragments(encoded)?;
    use super::fragments_impl::CmlFragmentsExt;
    fragments.encode_c()
}

// 将cml编码，转换成p模式的cml
pub fn cml_to_p(encoded: &str) -> Result<String, Box<dyn std::error::Error>> {
    let fragments = cml_to_fragments(encoded)?;
    use super::fragments_impl::CmlFragmentsExt;
    fragments.encode_p()
}

// 将cml编码，转换成q模式的cml
pub fn cml_to_q(encoded: &str) -> Result<String, Box<dyn std::error::Error>> {
    let fragments = cml_to_fragments(encoded)?;
    use super::fragments_impl::CmlFragmentsExt;
    fragments.encode_q()
}
