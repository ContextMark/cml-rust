use cml_rust::internal::fragments_impl::CmlFragmentsExt;
use cml_rust::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== CML Rust 版本测试 ===");

    // 测试基本编码
    let c_double = new(vec![
        "万有引力",
        ":",
        "牛顿",
        "+",
        "自然哲学的数学原理",
        "@",
        "1687 年",
    ])?;

    println!("原始数据: {:?}", c_double);

    // 测试不同编码模式
    let cml_a = c_double.encode_a()?;
    let cml_c = c_double.encode_c()?;
    let cml_p = c_double.encode_p()?;
    let cml_q = c_double.encode_q()?;

    println!("CML-A (双层Base58): {}", cml_a);
    println!("CML-C (双层Base64URL): {}", cml_c);
    println!("CML-P (单层明文混编): {}", cml_p);
    println!("CML-Q (双层混编): {}", cml_q);

    // 测试解码
    println!("\n=== 解码测试 ===");
    let decoded_a = cml_to_fragments(&cml_a)?;
    println!("从A模式解码: {:?}", decoded_a);

    let decoded_c = cml_to_fragments(&cml_c)?;
    println!("从C模式解码: {:?}", decoded_c);

    // 测试模式转换
    println!("\n=== 模式转换测试 ===");
    let a_to_c = cml_to_c(&cml_a)?;
    println!("A -> C: {}", a_to_c);

    let c_to_p = cml_to_p(&cml_c)?;
    println!("C -> P: {}", c_to_p);

    // 测试Markdown转换
    println!("\n=== Markdown转换测试 ===");
    let markdown = to_markdown(&cml_a);
    println!("Markdown: {}", markdown);

    let from_md = from_markdown(&markdown)?;
    println!("从Markdown解析: {:?}", from_md);

    // 测试验证
    println!("\n=== 验证测试 ===");
    println!("A模式验证: {:?}", is_cml(&cml_a));
    println!("C模式验证: {:?}", is_cml(&cml_c));
    println!("P模式验证: {:?}", is_cml(&cml_p));
    println!("Q模式验证: {:?}", is_cml(&cml_q));

    Ok(())
}
