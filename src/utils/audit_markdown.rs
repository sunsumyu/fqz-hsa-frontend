use pulldown_cmark::{Parser, Options, html};

pub fn render_markdown_basic(text: &str) -> String {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_FOOTNOTES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);
    let parser = Parser::new_ext(text, options);
    let mut html_output = String::new();
    html::push_html(&mut html_output, parser);
    html_output
}

pub fn render_markdown(text: &str) -> String {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_FOOTNOTES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);
    
    // 预清理所有非渲染类系统标签
    let mut processed = text.to_string();

    // 流式容器粘包自愈处理：:::thought
    while let Some(start) = processed.find(":::thought") {
        let after_start = start + ":::thought".len();
        if let Some(end) = processed[after_start..].find(":::") {
            let actual_end = after_start + end;
            let inner = &processed[after_start..actual_end];
            let inner_parsed = render_markdown_basic(inner);
            let replacement = format!("<details class=\"thought-tray\" style=\"margin: 12px 0; background: #f8fafc; border: 1px solid #e2e8f0; border-radius: 8px; overflow: hidden; box-shadow: 0 2px 4px rgba(0,0,0,0.02);\"><summary style=\"padding: 10px 16px; background: #f1f5f9; font-weight: 600; font-size: 13px; color: #475569; cursor: pointer; user-select: none; border-bottom: 1px solid #e2e8f0; list-style: none; display: flex; align-items: center;\">🧠 引擎推演轨迹 (点击展开)</summary><div class=\"thought-content\" style=\"padding: 16px; font-size: 13px; color: #334155; line-height: 1.6;\">{}</div></details>", inner_parsed);
            let mut new_processed = processed[..start].to_string();
            new_processed.push_str(&replacement);
            new_processed.push_str(&processed[actual_end + 3..]);
            processed = new_processed;
        } else {
            let inner = &processed[after_start..];
            let inner_parsed = render_markdown_basic(inner);
            let replacement = format!("<details class=\"thought-tray\" open style=\"margin: 12px 0; background: #f8fafc; border: 1px solid #e2e8f0; border-radius: 8px; overflow: hidden; box-shadow: 0 2px 8px rgba(56,189,248,0.2);\"><summary style=\"padding: 10px 16px; background: #e0f2fe; font-weight: 600; font-size: 13px; color: #0284c7; cursor: pointer; user-select: none; border-bottom: 1px solid #bae6fd; list-style: none;\">🔄 引擎高速推演中...</summary><div class=\"thought-content\" style=\"padding: 16px; font-size: 13px; color: #334155; line-height: 1.6;\">{}<span class=\"typing-dot\" style=\"background:#0284c7;display:inline-block;width:6px;height:6px;border-radius:50%;margin-left:4px;animation:blink 1s infinite;\"></span></div></details>", inner_parsed);
            let mut new_processed = processed[..start].to_string();
            new_processed.push_str(&replacement);
            processed = new_processed;
        }
    }

    // 物理取证执行记录：:::sql_trace
    while let Some(start) = processed.find(":::sql_trace") {
        let after_start = start + ":::sql_trace".len();
        if let Some(end) = processed[after_start..].find(":::") {
            let actual_end = after_start + end;
            let inner = &processed[after_start..actual_end];
            let replacement = format!("<div class=\"sql-evidence-box\" style=\"margin: 16px 0; background: #1e293b; border-radius: 8px; overflow: hidden; border: 1px solid #334155; box-shadow: 0 4px 6px -1px rgba(0, 0, 0, 0.1);\"><div class=\"sql-header\" style=\"padding: 8px 16px; background: #0f172a; color: #94a3b8; font-size: 12px; font-weight: 600; font-family: monospace; border-bottom: 1px solid #334155; display: flex; justify-content: space-between;\"><span>🛡️ 物理取证执行记录</span></div><pre style=\"margin: 0; padding: 16px; overflow-x: auto;\"><code class=\"language-sql\" style=\"color: #e2e8f0; font-family: Consolas, Monaco, monospace; font-size: 13px; line-height: 1.5;\">{}</code></pre></div>", inner.replace("<", "&lt;").replace(">", "&gt;"));
            let mut new_processed = processed[..start].to_string();
            new_processed.push_str(&replacement);
            new_processed.push_str(&processed[actual_end + 3..]);
            processed = new_processed;
        } else {
            let inner = &processed[after_start..];
            let replacement = format!("<div class=\"sql-evidence-box\" style=\"margin: 16px 0; background: #1e293b; border-radius: 8px; overflow: hidden; border: 1px solid #38bdf8; box-shadow: 0 0 12px rgba(56, 189, 248, 0.3);\"><div class=\"sql-header\" style=\"padding: 8px 16px; background: #0f172a; color: #38bdf8; font-size: 12px; font-weight: 600; font-family: monospace; border-bottom: 1px solid #334155;\"><span>⚡ 物理取证执行中...</span></div><pre style=\"margin: 0; padding: 16px; overflow-x: auto;\"><code class=\"language-sql\" style=\"color: #e2e8f0; font-family: Consolas, Monaco, monospace; font-size: 13px; line-height: 1.5;\">{}<span class=\"typing-dot\" style=\"background:#38bdf8;display:inline-block;width:6px;height:6px;border-radius:50%;margin-left:4px;animation:blink 1s infinite;\"></span></code></pre></div>", inner.replace("<", "&lt;").replace(">", "&gt;"));
            let mut new_processed = processed[..start].to_string();
            new_processed.push_str(&replacement);
            processed = new_processed;
        }
    }
    
    // 移除所有 [[[...]]] 标签 (除了前端渲染协议要求的)
    let protocol_tags = ["AUDIT_REPORT_V2", "END_REPORT"];
    // [Bug 修复] 旧实现遇到保留标签时 break 提前退出，导致其后所有协议标签泄漏到渲染层。
    // 改为索引推进式扫描：保留标签跳过（推进索引），可移除标签删除后原地继续。
    let mut scan = 0usize;
    while let Some(rel) = processed[scan..].find("[[[") {
        let start = scan + rel;
        if let Some(end_rel) = processed[start..].find("]]]") {
            let end = start + end_rel + 3;
            let tag_content = &processed[start + 3..start + end_rel];

            let should_keep = protocol_tags.iter().any(|p| tag_content.contains(p));

            if !should_keep {
                processed.replace_range(start..end, "");
            } else {
                scan = end;
            }
        } else {
            break;
        }
    }

    let is_v2_report = processed.contains("[[[AUDIT_REPORT_V2]]]");

    if is_v2_report {
        processed = processed.replace("[[[AUDIT_REPORT_V2]]]", "<div class=\"audit-v2-container\">")
                             .replace("[[[END_REPORT]]]", "</div>");

        processed = processed.replace("<StatGrid>", "<div class=\"audit-stat-grid\">")
                             .replace("</StatGrid>", "</div>");
        
        while let Some(start) = processed.find("<Stat ") {
            if let Some(end) = processed[start..].find("/>") {
                let full_tag = &processed[start..start + end + 2];
                let label = extract_attr(full_tag, "label").unwrap_or_default();
                let value = extract_attr(full_tag, "value").unwrap_or_default();
                let trend = extract_attr(full_tag, "trend").unwrap_or_default();
                let trend_html = if trend == "up" { "<span class=\"trend-up\">↑</span>" } else { "" };
                
                let replacement = format!(
                    "<div class=\"audit-stat-item\"><div class=\"stat-label\">{}</div><div class=\"stat-value\">{}{}</div></div>",
                    label, value, trend_html
                );
                processed = processed.replace(full_tag, &replacement);
            } else { break; }
        }

        while let Some(start) = processed.find("<ViolationCard ") {
            if let Some(tag_end) = processed[start..].find(">") {
                let opening_tag = &processed[start..start + tag_end + 1];
                let v_type = extract_attr(opening_tag, "type").unwrap_or_else(|| "abuse".to_string());
                let v_title = extract_attr(opening_tag, "title").unwrap_or_else(|| "未知违规".to_string());
                let v_amount = extract_attr(opening_tag, "amount").unwrap_or_else(|| "0".to_string());
                
                let replacement_head = format!(
                    "<div class=\"audit-card risk-{}\"><div class=\"card-badge\">{}</div><div class=\"card-title\">{}</div><div class=\"card-amount\">涉及到金额: {}元</div><div class=\"card-body\">",
                    v_type, 
                    if v_type == "fraud" { "严重欺诈" } else if v_type == "abuse" { "违规滥用" } else { "疑点筛查" },
                    v_title,
                    v_amount
                );
                processed = processed.replace(opening_tag, &replacement_head);
            } else { break; }
        }
        processed = processed.replace("</ViolationCard>", "</div></div>");

        processed = processed.replace("<EvidenceLink>", "<div class=\"evidence-link\">🔗 <span class=\"link-text\">证据追溯: ")
                             .replace("</EvidenceLink>", "</span></div>");
    }

    processed = format_policy_basis_blocks(&processed);

    let parser = Parser::new_ext(&processed, options);
    let mut html_output = String::new();
    html::push_html(&mut html_output, parser);
    
    html_output
}

fn extract_attr(tag: &str, attr: &str) -> Option<String> {
    let pattern = format!("{}=\"", attr);
    if let Some(start) = tag.find(&pattern) {
        let content_start = start + pattern.len();
        if let Some(end) = tag[content_start..].find("\"") {
            return Some(tag[content_start..content_start + end].to_string());
        }
    }
    None
}

/// 将单行紧凑的「政策依据」及同类分号密集结构化字段（如法律依据、违规事实、处置建议等）
/// 格式化为结构化卡片与分条列表，提升长法规条文与稽核结论的可读性。
fn format_policy_basis_blocks(input: &str) -> String {
    let mut out = Vec::new();
    let mut in_code_fence = false;

    for line in input.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            in_code_fence = !in_code_fence;
            out.push(line.to_string());
            continue;
        }
        if in_code_fence {
            out.push(line.to_string());
            continue;
        }

        if let Some((label, body, always_card)) = extract_structured_field(trimmed) {
            let clauses = split_top_level_semicolons(body);
            if clauses.is_empty() || (!always_card && clauses.len() < 2) {
                out.push(line.to_string());
                continue;
            }
            let inner_html = if clauses.len() == 1 {
                format!("<div class=\"policy-basis-body\">{}</div>", render_inline_markdown(&clauses[0]))
            } else {
                let items: String = clauses
                    .iter()
                    .map(|c| format!("<li>{}</li>", render_inline_markdown(c)))
                    .collect();
                format!("<ul class=\"policy-basis-list\">{}</ul>", items)
            };
            // 前后留空行，确保 pulldown_cmark 将其识别为独立 HTML 块而非包裹在 <p> 内
            out.push(String::new());
            out.push(format!(
                "<div class=\"policy-basis-card\"><div class=\"policy-basis-header\">{}</div>{}</div>",
                label, inner_html
            ));
            out.push(String::new());
        } else {
            out.push(line.to_string());
        }
    }

    out.join("\n")
}

/// 剥离行首可选的 Markdown 列表或引用前缀（如 `- `、`* `、`> `、`1. `）。
fn strip_markdown_line_prefix(mut s: &str) -> &str {
    loop {
        let prev = s;
        s = s.trim_start();
        if let Some(rest) = s.strip_prefix("> ") {
            s = rest;
            continue;
        }
        if let Some(rest) = s.strip_prefix("- ").or_else(|| s.strip_prefix("* ")) {
            s = rest;
            continue;
        }
        // 处理有序列表前缀如 `1. `、`2. `
        if let Some(dot_idx) = s.find(". ") {
            if dot_idx > 0 && dot_idx <= 3 && s[..dot_idx].chars().all(|c| c.is_ascii_digit()) {
                s = &s[dot_idx + 2..];
                continue;
            }
        }
        if s == prev {
            break;
        }
    }
    s.trim_start()
}

/// 提取结构化字段名、正文及是否单条也强制卡片化。
fn extract_structured_field(trimmed_line: &str) -> Option<(&'static str, &str, bool)> {
    // (标签名, 是否单条也渲染为卡片)
    const FIELD_SPECS: &[(&str, bool)] = &[
        ("政策依据", true),
        ("法律依据", true),
        ("法规依据", true),
        ("处罚依据", true),
        ("裁量基准", true),
        ("核查结论", false),
        ("审计结论", false),
        ("违规事实", false),
        ("主要问题", false),
        ("核查要点", false),
        ("核查建议", false),
        ("处置建议", false),
        ("整改要求", false),
        ("风险提示", false),
    ];

    let normalized = strip_markdown_line_prefix(trimmed_line);

    for &(label, always_card) in FIELD_SPECS {
        // 匹配 `**标签：**` / `**标签:**` / `**标签**：` / `**标签**:` / `标签：` / `标签:`
        let rest_opt = if let Some(after_bold) = normalized.strip_prefix("**").and_then(|s| s.strip_prefix(label)) {
            after_bold
                .strip_prefix("：**")
                .or_else(|| after_bold.strip_prefix(":**"))
                .or_else(|| after_bold.strip_prefix("**："))
                .or_else(|| after_bold.strip_prefix("**:"))
        } else if let Some(after_plain) = normalized.strip_prefix(label) {
            after_plain
                .strip_prefix('：')
                .or_else(|| after_plain.strip_prefix(':'))
        } else {
            None
        };

        if let Some(rest) = rest_opt {
            let body = rest.trim();
            if !body.is_empty() {
                return Some((label, body, always_card));
            }
        }
    }
    None
}

/// 仅在括号与引号嵌套深度为 0 时按中文分号 `；` 切分条款，避免误切引文内部标点。
fn split_top_level_semicolons(text: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut paren_depth = 0usize;
    let mut book_depth = 0usize;
    let mut in_single_quote = false;
    let mut in_double_quote = false;
    let mut start = 0usize;

    for (idx, ch) in text.char_indices() {
        match ch {
            '（' | '(' | '[' | '【' => paren_depth += 1,
            '）' | ')' | ']' | '】' => paren_depth = paren_depth.saturating_sub(1),
            '《' => book_depth += 1,
            '》' => book_depth = book_depth.saturating_sub(1),
            '\'' => in_single_quote = !in_single_quote,
            '"' => in_double_quote = !in_double_quote,
            '‘' => in_single_quote = true,
            '’' => in_single_quote = false,
            '“' => in_double_quote = true,
            '”' => in_double_quote = false,
            '；' if paren_depth == 0 && book_depth == 0 && !in_single_quote && !in_double_quote => {
                let seg = text[start..idx].trim();
                if !seg.is_empty() {
                    parts.push(seg.to_string());
                }
                start = idx + ch.len_utf8();
            }
            _ => {}
        }
    }

    let tail = text[start..].trim();
    if !tail.is_empty() {
        parts.push(tail.to_string());
    }
    parts
}

/// 渲染行内 Markdown（保留引文角标链接与加粗样式，去掉外层 `<p>` 包裹）。
fn render_inline_markdown(text: &str) -> String {
    let rendered = render_markdown_basic(text);
    let trimmed = rendered.trim();
    trimmed
        .strip_prefix("<p>")
        .and_then(|s| s.strip_suffix("</p>"))
        .unwrap_or(trimmed)
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_markdown_table_renders() {
        let md = "| 维度 | 命中 |\n|---|---|\n| 大额异常 | 1 |\n";
        let html = render_markdown_basic(md);
        assert!(html.contains("<table>"));
        assert!(html.contains("大额异常"));
    }

    #[test]
    fn test_unknown_protocol_tags_removed() {
        let md = "正文[[[ENGINE: X]]]中段[[[STATUS: Y]]]尾部";
        let html = render_markdown(md);
        assert!(!html.contains("[[[ENGINE"), "未知协议标签应被移除: {}", html);
        assert!(!html.contains("[[[STATUS"), "未知协议标签应被移除: {}", html);
        assert!(html.contains("正文"));
        assert!(html.contains("尾部"));
    }

    #[test]
    fn test_protocol_tags_after_keep_tag_still_removed() {
        // [Bug 回归] AUDIT_REPORT_V2 是保留标签，但其后的可移除标签不应因 break 提前终止而被泄漏
        let md = "[[[AUDIT_REPORT_V2]]]报告体[[[ENGINE: DeepSeek]]]结束";
        let html = render_markdown(md);
        assert!(
            !html.contains("[[[ENGINE"),
            "保留标签之后的协议标签仍应被移除: {}",
            html
        );
        assert!(html.contains("报告体"));
    }

    #[test]
    fn test_v2_stat_grid_rendering() {
        let md = "[[[AUDIT_REPORT_V2]]]<StatGrid><Stat label=\"发现条数\" value=\"12\" trend=\"up\"/></StatGrid>[[[END_REPORT]]]";
        let html = render_markdown(md);
        assert!(html.contains("audit-stat-item"), "Stat 组件应渲染: {}", html);
        assert!(html.contains("发现条数"));
        assert!(html.contains("12"));
        assert!(html.contains("trend-up"), "trend=up 应渲染上升箭头: {}", html);
    }

    #[test]
    fn test_violation_card_rendering() {
        let md = "[[[AUDIT_REPORT_V2]]]<ViolationCard type=\"fraud\" title=\"虚假住院\" amount=\"52000\">明细内容</ViolationCard>[[[END_REPORT]]]";
        let html = render_markdown(md);
        assert!(html.contains("严重欺诈"));
        assert!(html.contains("虚假住院"));
        assert!(html.contains("52000元"));
        assert!(html.contains("明细内容"));
    }

    #[test]
    fn test_sql_trace_escapes_inner_html() {
        let md = ":::sql_trace SELECT * FROM t WHERE a < 1 AND b > 2 :::";
        let html = render_markdown(md);
        assert!(html.contains("&lt;"), "sql 内容必须实体化: {}", html);
        assert!(!html.contains("WHERE a < 1"), "原始尖括号不得保留: {}", html);
        assert!(html.contains("物理取证执行记录"));
    }

    #[test]
    fn test_sql_trace_streaming_unbalanced() {
        // 流式场景：只有开始标记没有闭合
        let md = ":::sql_trace SELECT count(1) FROM bill";
        let html = render_markdown(md);
        assert!(html.contains("物理取证执行中"));
        assert!(html.contains("SELECT count(1) FROM bill"));
    }

    #[test]
    fn test_thought_tray_complete() {
        let md = ":::thought 推演步骤一：筛选大额异常 :::后续结论";
        let html = render_markdown(md);
        assert!(html.contains("引擎推演轨迹"));
        assert!(html.contains("推演步骤一"));
        assert!(html.contains("后续结论"));
        assert!(!html.contains(":::thought"), "容器标记不得残留: {}", html);
    }

    #[test]
    fn test_thought_tray_streaming_unbalanced() {
        let md = ":::thought 正在推演中";
        let html = render_markdown(md);
        assert!(html.contains("引擎高速推演中"));
        assert!(html.contains("正在推演中"));
    }

    #[test]
    fn test_thought_tray_nested_content_no_panic() {
        // 嵌套场景不得 panic，且外层容器应渲染
        let md = ":::thought 外层 :::thought 内层 ::: 结束";
        let html = render_markdown(md);
        assert!(html.contains("引擎推演轨迹"), "外层容器应渲染: {}", html);
    }

    #[test]
    fn test_incomplete_protocol_prefix_left_for_decoder() {
        // 未闭合协议标记交由上层解码器处理，此处仅要求不 panic 且文本保留
        let md = "文本[[[ENGINE: 截断";
        let html = render_markdown(md);
        assert!(html.contains("文本"));
    }

    #[test]
    fn test_policy_basis_formats_semicolon_clauses_into_list() {
        let md = "**政策依据:** 《医疗保障基金使用监督管理条例》（国务院令[735]号）第十九条；《医疗保障基金使用监督管理条例》第十五条第二款关于'以虚构医药服务；伪造文书'的禁止性规定；另参照《管理办法》（医保发[2022]25号）第八条[1](#cite:c1)";
        let html = crate::utils::sanitize::sanitize_html(&render_markdown(md));
        assert!(html.contains("policy-basis-card"), "应渲染政策依据卡片: {}", html);
        assert!(html.contains("policy-basis-list"), "多条法规应渲染为分条列表: {}", html);
        assert_eq!(html.matches("<li>").count(), 3, "引号内的分号不应被错误切分: {}", html);
        assert!(html.contains("href=\"#cite:c1\""), "引文角标链接应保留: {}", html);
    }

    #[test]
    fn test_policy_basis_single_clause_renders_body() {
        let md = "**政策依据：** 《医疗保障基金使用监督管理条例》第十九条。";
        let html = render_markdown(md);
        assert!(html.contains("policy-basis-card"));
        assert!(html.contains("policy-basis-body"));
        assert!(!html.contains("policy-basis-list"));
    }

    #[test]
    fn test_structured_field_list_prefix_and_multi_clause_suggestion() {
        let md = "- **核查建议：** 调取近三个月门诊处方明细；核对特慢病患者跨院就诊频次；约谈相关责任医师。\n> **核查结论：** 暂未发现异常。";
        let html = render_markdown(md);
        assert!(html.contains("policy-basis-header\">核查建议</div>"), "带列表前缀的核查建议应卡片化: {}", html);
        assert_eq!(html.matches("<li>").count(), 3, "三条建议应拆分为列表: {}", html);
        assert!(!html.contains("policy-basis-header\">核查结论</div>"), "单句核查结论不应过度卡片化: {}", html);
        assert!(html.contains("暂未发现异常。"));
    }
}
