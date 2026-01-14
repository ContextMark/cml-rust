use super::grammar::*;
use base58::ToBase58;
use base64::{engine::general_purpose, Engine as _};

// New 将平铺的字符串切片转换为双列表结构的 CmlFragments
// 输入示例: vec!["user", "@", "domain", ".", "com"]
// 输出示例: Tokens: ["user", "domain", "com"], Relations: ["@", "."]
pub fn new(arr: Vec<String>) -> Result<CmlFragments, Box<dyn std::error::Error>> {
    let size = arr.len();

    // 1. 基础校验：CML 物理特性要求序列必须是奇数 (T R T R T)
    if size == 0 {
        return Err("切片不能为空".into());
    }
    if size % 2 == 0 {
        return Err("CML 序列长度必须为奇数（Token 与 关系符 必须交替出现）".into());
    }

    // 2. 预分配内存：已知长度，直接分配以提升性能
    let token_count = (size / 2) + 1;
    let relation_count = size / 2;

    let mut fragments = CmlFragments {
        tokens: Vec::with_capacity(token_count),
        relations: Vec::with_capacity(relation_count),
    };

    // 3. 拆解序列
    for (i, val) in arr.iter().enumerate() {
        if i % 2 == 0 {
            // 偶数索引一定是 Token
            fragments.tokens.push(val.clone());
        } else {
            // 奇数索引一定是 Relation
            const SEPS: &str = "@.+: ";
            // CML 规范定义的五个合法符：@, ., +, :, 空格
            if val.len() != 1 || !SEPS.contains(val.chars().next().unwrap()) {
                return Err(format!("语法错误: CML禁止以关系符开头:'{}'", val).into());
            }
            fragments.relations.push(val.clone());
        }
    }

    Ok(fragments)
}

pub trait CmlFragmentsExt {
    /**
    --- 一、基元序列检查 ---
    */

    // 检查 CmlFragments 是否符合奇偶性特征
    // CML 规则：Token 数量必须比 Relations 数量多 1 (即：T R T R T)
    fn is_valid(&self) -> Result<(), Box<dyn std::error::Error>>;

    /**
    ------------------------ 编码类方法 --------------------------
    */

    // EncodeA 编码成 a 模式：双层 base58
    // 字符集普适性最好，但性能不理想，适用于对字符集安全性要求极高的场景
    fn encode_a(&self) -> Result<String, Box<dyn std::error::Error>>;

    // EncodeC 编码成 c 模式：双层 base64 (高性能)
    // 适合大规模、高并发处理场景
    fn encode_c(&self) -> Result<String, Box<dyn std::error::Error>>;

    // EncodeP 编码成 p 模式：单层明文混编
    // 保持最小熵增，提供最佳的可读性与长度比
    fn encode_p(&self) -> Result<String, Box<dyn std::error::Error>>;

    // EncodeQ 编码成 q 模式：双层混编
    // 在不可读的前提下，通过智能判断减少不必要的 Base64 转换，提供最小熵增
    fn encode_q(&self) -> Result<String, Box<dyn std::error::Error>>;

    /**
    --- 辅助逻辑：内部 Payload 构建 ---
    */

    // 处理 P 和 Q 模式共用的混编逻辑
    // 如果 Token 包含保留字符，则进行 Base64 处理并标记索引
    fn build_base64_url_payload(&self) -> String;
}

impl CmlFragmentsExt for CmlFragments {
    /**
    --- 一、基元序列检查 ---
    */

    // 检查 CmlFragments 是否符合奇偶性特征
    // CML 规则：Token 数量必须比 Relations 数量多 1 (即：T R T R T)
    fn is_valid(&self) -> Result<(), Box<dyn std::error::Error>> {
        let t_len = self.tokens.len();
        let r_len = self.relations.len();

        if t_len == 0 {
            return Err("CML基元双序列的token序列不应为空".into());
        }
        if t_len != r_len + 1 {
            return Err(format!(
                "CML基元双序列组成不合法: Token数量({})与关系符数量({})不匹配",
                t_len, r_len
            )
            .into());
        }
        Ok(())
    }

    /**
    ------------------------ 编码类方法 --------------------------
    */

    // EncodeA 编码成 a 模式：双层 base58
    // 字符集普适性最好，但性能不理想，适用于对字符集安全性要求极高的场景
    fn encode_a(&self) -> Result<String, Box<dyn std::error::Error>> {
        self.is_valid()?;

        let mut sb = String::new();
        // 遍历 Tokens 和 Relations 进行交替拼接
        for (i, token) in self.tokens.iter().enumerate() {
            // Token 级 base58 编码
            sb.push_str(&token.as_bytes().to_base58());

            // 拼接触点关系符（最后一个 Token 后没有关系符）
            if i < self.relations.len() {
                sb.push_str(&self.relations[i]);
            }
        }

        // 整体进行二次 base58 编码
        let payload = sb.as_bytes().to_base58();
        Ok(format!("a{}", payload))
    }

    // EncodeC 编码成 c 模式：双层 base64 (高性能)
    // 适合大规模、高并发处理场景
    fn encode_c(&self) -> Result<String, Box<dyn std::error::Error>> {
        self.is_valid()?;

        let mut sb = String::new();
        for (i, token) in self.tokens.iter().enumerate() {
            // Token 级 base64 编码
            sb.push_str(&general_purpose::URL_SAFE_NO_PAD.encode(token.as_bytes()));
            // 拼接触点关系符（最后一个 Token 后没有关系符）
            if i < self.relations.len() {
                sb.push_str(&self.relations[i]);
            }
        }

        // 整体进行二次 base64 编码
        let payload = general_purpose::URL_SAFE_NO_PAD.encode(sb.as_bytes());
        Ok(format!("c{}", payload))
    }

    // EncodeP 编码成 p 模式：单层明文混编
    // 保持最小熵增，提供最佳的可读性与长度比
    fn encode_p(&self) -> Result<String, Box<dyn std::error::Error>> {
        self.is_valid()?;
        Ok(format!("p{}", self.build_base64_url_payload()))
    }

    // EncodeQ 编码成 q 模式：双层混编
    // 在不可读的前提下，通过智能判断减少不必要的 Base64 转换，提供最小熵增
    fn encode_q(&self) -> Result<String, Box<dyn std::error::Error>> {
        self.is_valid()?;
        let payload = self.build_base64_url_payload();
        Ok(format!(
            "q{}",
            general_purpose::URL_SAFE_NO_PAD.encode(payload.as_bytes())
        ))
    }

    /**
    --- 辅助逻辑：内部 Payload 构建 ---
    */

    // 处理 P 和 Q 模式共用的混编逻辑
    // 如果 Token 包含保留字符，则进行 Base64 处理并标记索引
    fn build_base64_url_payload(&self) -> String {
        let mut sb = String::new();

        //检查每一个token，对包含保留字符集的进行强制编码
        for (i, token) in self.tokens.iter().enumerate() {
            // 调用独立函数处理单个 token
            sb.push_str(&process_token(token));

            // 拼接关系符，关系符数量少1
            if i < self.relations.len() {
                sb.push_str(&self.relations[i]);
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
