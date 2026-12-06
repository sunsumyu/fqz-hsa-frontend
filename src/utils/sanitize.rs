/// 极简 HTML 白名单过滤
///
/// 功能：
/// 1. 仅放行 markdown 渲染产生的安全标签（details/summary/div/span/p/br/strong/em/ul/ol/li/table/thead/tbody/tr/th/td/pre/code/blockquote/h1-h6/a/img/hr）
/// 2. 泛化移除所有内联事件处理器（任意 `on*` 形式的属性名，而非固定清单）
/// 3. 移除 javascript: 协议链接（含实体编码与 scheme 内嵌控制字符的变体）
/// 4. 移除 data:text/html 等危险 data URI
///
/// 返回：转义到 HTML 实体后输出的字符串，防止执行
pub fn sanitize_html(html: &str) -> String {
    const ALLOWED_TAGS: &[&str] = &[
        "details", "summary", "div", "span", "p", "br", "strong", "em",
        "b", "i", "u", "s",
        "ul", "ol", "li", "table", "thead", "tbody", "tr", "th", "td",
        "pre", "code", "blockquote", "h1", "h2", "h3", "h4", "h5", "h6",
        "a", "img", "hr", "sup", "sub",
    ];

    let mut result = String::with_capacity(html.len());
    let mut i = 0;
    let bytes = html.as_bytes();

    while i < bytes.len() {
        if bytes[i] == b'<' {
            // 查找标签结束 '>' 的位置
            if let Some(end) = html[i..].find('>') {
                let tag_full = &html[i..=i + end];
                let tag_inner = &tag_full[1..tag_full.len() - 1]; // 去掉 < >

                // 判断是否是闭合标签 </tag>
                let tag_name = if tag_inner.starts_with('/') {
                    &tag_inner[1..]
                } else {
                    tag_inner
                };

                // 提取纯标签名（去掉所有属性）
                let tag_name = tag_name
                    .split_whitespace()
                    .next()
                    .unwrap_or("")
                    .to_lowercase();

                // 检查是否在白名单中
                if !ALLOWED_TAGS.contains(&tag_name.as_str()) {
                    // 非白名单标签：转义后输出（不执行）
                    let escaped = format!("&lt;{}&gt;", tag_inner);
                    result.push_str(&escaped);
                    i += end + 1;
                    continue;
                }

                // 检查属性中是否有危险属性
                if has_dangerous_attrs(tag_full) {
                    // 危险属性：转义标签
                    let escaped = format!("&lt;{}&gt;", tag_inner);
                    result.push_str(&escaped);
                } else {
                    // 安全：直接输出
                    result.push_str(tag_full);
                }
                i += end + 1;
            } else {
                // 未闭合标签：转义 '<' 后输出，防止浏览器容错解析与后续内容拼接成活标签
                let escaped = html[i..].replace('<', "&lt;");
                result.push_str(&escaped);
                break;
            }
        } else {
            // 寻找下一个 '<' 的位置，中间的文本直接输出（已被 render_markdown HTML 转义）
            if let Some(offset) = html[i..].find('<') {
                let next = i + offset;
                result.push_str(&html[i..next]);
                i = next;
            } else {
                result.push_str(&html[i..]);
                break;
            }
        }
    }

    result
}

/// 将属性值中的 HTML 实体还原为原始字符
///
/// 浏览器解析属性值时会先做实体解码，因此过滤检查必须先解码再匹配，
/// 否则 `javascript&#58;alert(1)` 之类的编码变体会绕过检测。
fn decode_html_entities(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] != '&' {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        // 尝试解析 &xxx; 形式
        if let Some(semi_rel) = chars[i + 1..].iter().position(|&c| c == ';') {
            let name: String = chars[i + 1..i + 1 + semi_rel].iter().collect();
            let decoded = if let Some(hex) = name.strip_prefix("#x").or_else(|| name.strip_prefix("#X")) {
                u32::from_str_radix(hex, 16).ok().and_then(char::from_u32)
            } else if let Some(dec) = name.strip_prefix('#') {
                dec.parse::<u32>().ok().and_then(char::from_u32)
            } else {
                match name.as_str() {
                    "colon" => Some(':'),
                    "semi" => Some(';'),
                    "sol" => Some('/'),
                    "NewLine" => Some('\n'),
                    "Tab" => Some('\t'),
                    "amp" => Some('&'),
                    "quot" => Some('"'),
                    "apos" => Some('\''),
                    "lt" => Some('<'),
                    "gt" => Some('>'),
                    _ => None,
                }
            };
            if let Some(c) = decoded {
                out.push(c);
                i += semi_rel + 2;
                continue;
            }
        }
        // 非 recognized 实体：原样保留 '&'
        out.push('&');
        i += 1;
    }
    out
}

/// 将引号内的值与引号外的属性名分词
///
/// 返回 (属性名, 属性值) 序列；值仅在引号内提取，未加引号的值返回空串但仍保留名字
fn extract_attr_pairs(tag_inner: &str) -> Vec<(String, String)> {
    let mut pairs = Vec::new();
    let mut current_name = String::new();
    let mut current_value = String::new();
    let mut in_quote: Option<char> = None;
    let mut seen_eq = false;

    let mut flush = |name: &mut String, value: &mut String, seen: &mut bool| {
        if !name.is_empty() {
            pairs.push((std::mem::take(name), std::mem::take(value)));
        }
        *seen = false;
    };

    for ch in tag_inner.chars() {
        match in_quote {
            Some(q) => {
                if ch == q {
                    in_quote = None;
                } else {
                    current_value.push(ch);
                }
            }
            None => {
                if ch == '"' || ch == '\'' {
                    in_quote = Some(ch);
                    seen_eq = true; // 引号开始意味着进入值区域
                } else if ch == '=' {
                    seen_eq = true;
                } else if ch.is_whitespace() {
                    flush(&mut current_name, &mut current_value, &mut seen_eq);
                } else if seen_eq {
                    // 未加引号的值：累积到值中（简化处理，够用于危险检测）
                    current_value.push(ch);
                } else {
                    current_name.push(ch);
                }
            }
        }
    }
    flush(&mut current_name, &mut current_value, &mut seen_eq);
    pairs
}

/// 判断属性名是否形如内联事件处理器（on + 至少 3 个字母）
///
/// 泛化规则覆盖 ontoggle/onpointerover/onwheel/oncontextmenu 等未列入固定清单的变体；
/// 要求至少 3 个后续字母以避免误伤 one=/once=/only= 之类的普通属性名。
fn looks_like_event_attr(name_lower: &str) -> bool {
    if let Some(rest) = name_lower.strip_prefix("on") {
        rest.chars().take_while(|c| c.is_ascii_alphabetic()).count() >= 3
    } else {
        false
    }
}

/// 检查标签是否包含危险属性
///
/// 危险属性包括：
/// - 任意 `on*` 形式的内联事件处理器
/// - javascript:/vbscript: 协议链接（含实体编码、控制字符混淆变体）
/// - data:text/html 等数据 URL
fn has_dangerous_attrs(tag: &str) -> bool {
    let tag_inner = tag
        .strip_prefix('<')
        .and_then(|s| s.strip_suffix('>'))
        .unwrap_or(tag);
    // 跳过闭合标签的 '/'
    let tag_inner = tag_inner.strip_prefix('/').unwrap_or(tag_inner);
    let lower_inner = tag_inner.to_lowercase();

    for (name, value) in extract_attr_pairs(&lower_inner) {
        // 1. 泛化事件处理器检测（属性名）
        if looks_like_event_attr(&name) {
            return true;
        }
        // 2. URL 型属性值检测：实体解码 + 剥离空白/控制字符后匹配 scheme
        let decoded = decode_html_entities(&value);
        let normalized: String = decoded
            .chars()
            .filter(|c| !c.is_whitespace() && !c.is_control())
            .collect::<String>()
            .to_lowercase();
        if normalized.contains("javascript:")
            || normalized.contains("vbscript:")
            || normalized.contains("data:text/html")
            || normalized.contains("data:text/javascript")
            || normalized.contains("data:application/javascript")
        {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sanitize_basic() {
        let html = r#"<p>Hello <b>world</b>!</p>"#;
        let sanitized = sanitize_html(html);
        // 白名单标签应保留
        assert!(sanitized.contains("<p>"));
        assert!(sanitized.contains("<b>"));
    }

    #[test]
    fn test_sanitize_script_removal() {
        let html = r#"<script>alert('xss')</script>"#;
        let sanitized = sanitize_html(html);
        // script 标签必须被转义，不能以可执行形式存在
        assert!(!sanitized.contains("<script>"));
        assert!(!sanitized.contains("</script>"));
        assert!(sanitized.contains("&lt;script&gt;"));
    }

    #[test]
    fn test_sanitize_onclick_removal() {
        let html = r#"<div onclick="alert(1)" data-id="123">Click me</div>"#;
        let sanitized = sanitize_html(html);
        // div 在白名单中，但 onclick 是危险属性 → 整个标签应被转义
        assert!(!sanitized.contains("<div"));
        assert!(sanitized.contains("&lt;div"));
    }

    #[test]
    fn test_sanitize_href_link() {
        let html = r#"<a href="https://example.com">Example</a>"#;
        let sanitized = sanitize_html(html);
        // 安全链接应保留
        assert!(sanitized.contains("<a"));
        assert!(sanitized.contains("href="));
    }

    #[test]
    fn test_sanitize_javascript_click() {
        let html = r#"<a href="javascript:alert('xss')">Click</a>"#;
        let sanitized = sanitize_html(html);
        // 包含 javascript: 的标签应被转义，不能以可执行形式存在
        assert!(!sanitized.contains("<a"));
        assert!(sanitized.contains("&lt;a"));
    }

    // --- [安全加固测试] 以下用例针对白名单标签 + 未列入清单的 on* 事件属性 ---

    #[test]
    fn test_sanitize_ontoggle_unlisted_handler() {
        // details 在白名单中，ontoggle 不在旧的固定清单中 → 必须整体转义
        let html = r#"<details ontoggle="alert(1)" open>内容</details>"#;
        let sanitized = sanitize_html(html);
        assert!(!sanitized.contains("<details"), "ontoggle 应被视为危险属性: {}", sanitized);
        assert!(sanitized.contains("&lt;details"), "应转义输出: {}", sanitized);
    }

    #[test]
    fn test_sanitize_onpointerover_unlisted_handler() {
        let html = r#"<div onpointerover="alert(1)">悬停触发</div>"#;
        let sanitized = sanitize_html(html);
        assert!(!sanitized.contains("<div"), "onpointerover 应被视为危险属性: {}", sanitized);
    }

    #[test]
    fn test_sanitize_onwheel_and_oninput_unlisted() {
        let html = r#"<span onwheel="alert(1)" oninput="alert(2)">x</span>"#;
        let sanitized = sanitize_html(html);
        assert!(!sanitized.contains("<span"), "onwheel/oninput 应被视为危险属性: {}", sanitized);
    }

    #[test]
    fn test_sanitize_oncontextmenu_unlisted() {
        let html = r#"<p oncontextmenu="alert(1)">右键触发</p>"#;
        let sanitized = sanitize_html(html);
        assert!(!sanitized.contains("<p>"), "oncontextmenu 应被视为危险属性: {}", sanitized);
    }

    // --- [安全加固测试] 实体编码绕过 ---

    #[test]
    fn test_sanitize_entity_encoded_javascript() {
        // &#58; 是 ':' 的实体编码，浏览器解析属性时会还原 → 必须拦截
        let html = r#"<a href="javascript&#58;alert(1)">点击</a>"#;
        let sanitized = sanitize_html(html);
        assert!(!sanitized.contains("<a"), "实体编码的 javascript: 应被拦截: {}", sanitized);
    }

    #[test]
    fn test_sanitize_entity_encoded_full_word() {
        // &#106; = 'j'，整词实体编码
        let html = r#"<a href="&#106;avascript:alert(1)">点击</a>"#;
        let sanitized = sanitize_html(html);
        assert!(!sanitized.contains("<a"), "整词实体编码应被拦截: {}", sanitized);
    }

    #[test]
    fn test_sanitize_scheme_with_embedded_whitespace() {
        // 浏览器会剥离 scheme 内部的 tab/newline → "jav\tascript:" 实际可执行
        let html = "<a href=\"jav\tascript:alert(1)\">点击</a>";
        let sanitized = sanitize_html(html);
        assert!(!sanitized.contains("<a"), "scheme 内嵌控制字符应被拦截: {}", sanitized);
    }

    // --- [安全加固测试] 未闭合标签 ---

    #[test]
    fn test_sanitize_unclosed_dangerous_tag_escaped() {
        let html = "<script src=\"evil.js\"";
        let sanitized = sanitize_html(html);
        assert!(
            !sanitized.contains("<script"),
            "未闭合的危险标签也应被转义，防止浏览器容错解析: {}",
            sanitized
        );
    }

    // --- 回归守卫：已知应拦截的向量保持拦截 ---

    #[test]
    fn test_sanitize_mixed_case_scheme() {
        let html = r#"<a href="JaVaScRiPt:alert(1)">x</a>"#;
        let sanitized = sanitize_html(html);
        assert!(!sanitized.contains("<a"));
    }

    #[test]
    fn test_sanitize_leading_whitespace_scheme() {
        let html = r#"<a href="  javascript:alert(1)">x</a>"#;
        let sanitized = sanitize_html(html);
        assert!(!sanitized.contains("<a"));
    }

    #[test]
    fn test_sanitize_onerror_img() {
        let html = r#"<img src=x onerror="alert(1)">"#;
        let sanitized = sanitize_html(html);
        assert!(!sanitized.contains("<img"));
    }

    #[test]
    fn test_sanitize_data_text_html() {
        let html = r#"<a href="data:text/html;base64,PHNjcmlwdD4=">x</a>"#;
        let sanitized = sanitize_html(html);
        assert!(!sanitized.contains("<a"));
    }

    // --- 正常内容不受影响 ---

    #[test]
    fn test_sanitize_safe_attributes_preserved() {
        let html = r#"<a href="https://example.com" title="示例链接">Example</a>"#;
        let sanitized = sanitize_html(html);
        assert!(sanitized.contains("<a"), "正常属性不应误伤: {}", sanitized);
        assert!(sanitized.contains("href=\"https://example.com\""));
    }

    #[test]
    fn test_sanitize_plain_text_passthrough() {
        // 已被 markdown 渲染实体化的文本应原样透传
        let html = "<p>1 &lt; 2 且 a &lt; b</p>";
        let sanitized = sanitize_html(html);
        assert_eq!(sanitized, html, "实体化文本不应被二次处理: {}", sanitized);
    }
}
