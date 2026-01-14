/**
Markdown转换不列入语法内核:
1、视为上层内置的方法，UI编辑器和语法编码器应该分层
2、也不适用大规模计算，也没必要
3、同时也可以提供一个反向的方法，剔除换行、多空格等规范写法
*/
use super::fragments::cml_to_fragments;

// 将原始的 CML 编码字符串还原为人类可读的 Markdown（行内代码风格）
pub fn to_markdown(encoded: &str) -> String {
    let mut sb = String::new();

    //先反解成双序列
    let fragments = match cml_to_fragments(encoded) {
        Ok(f) => f,
        Err(_) => return String::new(),
    };

    for (i, token) in fragments.tokens.iter().enumerate() {
        // 1. 写入 Token（行内代码，符合 CommonMark）
        sb.push_str(&wrap_inline_code(token));

        // 2. 写入关系符（最后一个 Token 后没有关系符）
        if i < fragments.relations.len() {
            sb.push_str(&fragments.relations[i]);
        }
    }

    sb
}

// wrapInlineCode 使用"比内容中连续反引号更多的反引号"包裹行内代码
// CommonMark 规则：
// - 行内代码可以用任意数量的反引号包裹
// - 包裹符数量必须 > 内容中最长连续反引号数量
// 输入ab，输出`ab`，输入a`b，输出```a`b```
fn wrap_inline_code(s: &str) -> String {
    let mut max_run = 0; // 记录全局发现过的"最长连续长度"
    let mut cur = 0; // 记录当前正在数着的"连续长度"

    for r in s.chars() {
        //如果有反引号字符字符
        if r == '`' {
            cur += 1;
            if cur > max_run {
                max_run = cur;
            }
        } else {
            cur = 0;
        }
    }

    let wrap = "`".repeat(max_run + 1);
    // 如果要包裹的内容以 ` 开头或结尾，或者为了安全起见统一加空格
    // 规范要求：如果加了空格，首尾必须成对加，渲染器会自动剔除首尾各一个空格
    if s.starts_with('`') || s.ends_with('`') {
        format!("{} {} {}", wrap, s, wrap)
    } else {
        format!("{}{}{}", wrap, s, wrap)
    }
}

// fromMarkdown 将人类可读的 Markdown 还原为 CML 编码前的原始字符串
// 严格按照：1.全局压缩 -> 2.识别反引号包裹的Token -> 3.识别单字符关系符
// 处理规则：
// 1. 先一刀切，将连续空格 / 换行 / tab，需要反向统一压缩为单个空格，在语义上通常没有意义
// 2、按反引号包裹token+连接单字符关系符的规则进行切分，解析出基元序列
// 3. 确保不同token之间的关系分隔符，都是单字符
// 4. 识别用任意数量反引号包括token内部反引号的情况，因为冲突，所以不需要支持代码块（``` 独占一行的情况）——视为非法或普通文本，跨行的代码块可以视为一个token
// FromMarkdown 严格执行：全局空白压缩 -> 识别反引号序列 -> 提取单字符关系符
pub fn from_markdown(md: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    // --- 第一步：执行"一刀切"预处理 ---
    // 根据规则：将连续的空格、换行、Tab 统一压缩为单个空格，消除无意义的格式噪声
    let normalized = normalize_whitespace(md);

    let mut result = Vec::new();
    let mut current = String::new();
    const SEPS: &str = "@.+: "; // CML 规范定义的 5 类合法单字符关系符

    // 转换为字符向量以便使用字符索引
    let chars: Vec<char> = normalized.chars().collect();
    let n = chars.len();
    let mut i = 0;

    // commit_token 是一个内部辅助函数，用于将当前积累的普通文本提交为 Token
    fn commit_token(current: &mut String, result: &mut Vec<String>) {
        if !current.is_empty() {
            result.push(current.clone());
            current.clear();
        }
    }

    // --- 第二步：流式扫描解析 ---
    while i < n {
        // 场景 A：处理反引号包裹 (优先级最高，用于保护内部包含分隔符的 Token)
        if chars[i] == '`' {
            // 1. 计算起始反引号的数量 (支持 `` 或 ``` 等任意长度)
            let mut j = i;
            while j < n && chars[j] == '`' {
                j += 1;
            }
            let wrap_len = j - i;

            // 2. 寻找匹配的闭合反引号组
            let mut found_match = false;
            let mut k = j;
            while k <= n - wrap_len {
                // 匹配条件：长度一致且其后不再紧跟反引号
                if chars[k..k + wrap_len] == chars[i..j] {
                    if k + wrap_len == n || (k + wrap_len < n && chars[k + wrap_len] != '`') {
                        commit_token(&mut current, &mut result); // 提交包裹前的普通文本
                                                                 // 从字符索引转换为字符串
                        let token: String = chars[j..k].iter().collect();
                        result.push(token); // 将包裹内的原始内容作为独立 Token
                        i = k + wrap_len;
                        found_match = true;
                        break;
                    } else if k + wrap_len == n {
                        commit_token(&mut current, &mut result); // 提交包裹前的普通文本
                                                                 // 从字符索引转换为字符串
                        let token: String = chars[j..k].iter().collect();
                        result.push(token); // 将包裹内的原始内容作为独立 Token
                        i = k + wrap_len;
                        found_match = true;
                        break;
                    }
                }
                k += 1;
            }

            // 【异常处理】：如果反引号未闭合，视为语法错误
            if !found_match {
                return Err(format!("语法错误: 索引 {} 处发现未闭合的反引号", i).into());
            }
            continue;
        }

        // 场景 B：处理单字符关系分隔符
        let char = chars[i];
        if SEPS.contains(char) {
            commit_token(&mut current, &mut result); // 提交分隔符左侧的文本
            result.push(char.to_string()); // 关系符本身作为独立元素
        } else {
            current.push(char);
        }
        i += 1;
    }

    commit_token(&mut current, &mut result); // 提交末尾剩余的文本

    // --- 第三步：CML 物理结构严格校验 ---
    // 规则：CML 必须是 <Token> <Relation> <Token> 的交替结构

    let count = result.len();
    if count == 0 {
        return Err("解析失败: 输入内容未包含有效基元".into());
    }

    // 1. 长度校验：交替序列的元素总数必须是奇数
    if count % 2 == 0 {
        return Err("语法错误: CML 序列不完整，不能以关系符开头或结尾".into());
    }

    // 2. 序列内容校验：遍历检查每一位的物理属性
    for (i, val) in result.iter().enumerate() {
        if i % 2 != 0 {
            // 奇数位 (1, 3, 5...) 必须是单字符关系符
            if val.len() != 1 || !SEPS.contains(val.chars().next().unwrap()) {
                return Err(format!("语法错误: 位置 {} 期望关系符，实际得到 '{}'", i, val).into());
            }
        } else {
            // 偶数位 (0, 2, 4...) 必须是 Token
            // 额外检查：确保 Token 位（即当前关系符的前后）不是空的
            if val.is_empty() {
                return Err(format!("语法错误:Token不应该是空串 (索引 {})", i).into());
            }
        }
    }
    Ok(result)
}

// normalizeWhitespace 将所有连续的空白字符（空格、换行、制表符）压缩为单个空格
fn normalize_whitespace(s: &str) -> String {
    let mut sb = String::new();
    let mut in_space = false; // 标记当前是否正处于空白序列中

    for r in s.chars() {
        match r {
            ' ' | '\n' | '\r' | '\t' => {
                // 如果是空白序列的第一个字符，则写入空格；后续连续的直接跳过
                if !in_space {
                    sb.push(' ');
                    in_space = true;
                }
            }
            _ => {
                sb.push(r);
                in_space = false; // 遇到非空白字符，重置标记
            }
        }
    }
    sb.trim().to_string() // 移除整体首尾可能残留的空格
}
