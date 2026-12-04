use serde::{Deserialize, Serialize};

/// 智能稽核领域事件 (Agent Event)
/// 强类型领域事件，将底层的协议标记与流式文本彻底解耦
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum AgentEvent {
    /// 纯文本分块（用于气泡内容追加）
    TextChunk(String),
    /// 算力引擎身份通知（如 [[[ENGINE: DeepSeek-R1]]]）
    EngineIdent(String),
    /// 系统业务状态通知（如 [[[STATUS: 物理取证中]]]）
    StatusUpdate(String),
    /// 算力治理指标数据包（如 [[[RESOURCE: {...}]]]）
    ResourceMetric { cost: f64, role: String, tokens: usize },
    /// 记忆宫殿拓扑包（如 [[[PALACE: {...}]]]）
    PalacePacket(String),
    /// Token 耗尽或限流预警
    OutOfToken(String),
    /// 轮次流式传输结束
    TurnFinished,
    /// 运行时错误
    Error(String),
}

/// 状态机协议解码器 (Stateful Protocol Decoder)
/// 负责跨分块自动拼装粘包、剥离协议报文并输出纯净领域事件流
#[derive(Default)]
pub struct ProtocolDecoder {
    buffer: String,
}

impl ProtocolDecoder {
    pub fn new() -> Self {
        Self { buffer: String::new() }
    }

    /// 解码单批原始输入字符串分块，自动处理跨分块断裂，返回领域事件列表
    pub fn decode_chunk(&mut self, incoming: &str) -> Vec<AgentEvent> {
        let mut events = Vec::new();
        self.buffer.push_str(incoming);

        loop {
            if let Some(start) = self.buffer.find("[[[") {
                if let Some(end_) = self.buffer[start..].find("]]]") {
                    let end = start + end_ + 3;
                    if start > 0 {
                        let text_before = self.buffer[..start].to_string();
                        events.push(AgentEvent::TextChunk(text_before));
                    }
                    let packet = &self.buffer[start..end];
                    if packet.starts_with("[[[RESOURCE:") {
                        let json_slice = &packet["[[[RESOURCE:".len()..packet.len() - 3];
                        let normalized = json_slice.replace('\'', "\"");
                        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&normalized) {
                            let cost = val.get("cost").and_then(|v| v.as_f64()).unwrap_or(0.0);
                            let role = val.get("role").and_then(|v| v.as_str()).unwrap_or("IDLE").to_string();
                            let prompt = val.get("prompt").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
                            let completion = val.get("completion").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
                            events.push(AgentEvent::ResourceMetric {
                                cost,
                                role,
                                tokens: prompt + completion,
                            });
                        }
                    } else if packet.starts_with("[[[ENGINE:") {
                        let engine_name = packet["[[[ENGINE:".len()..packet.len() - 3].trim().to_string();
                        events.push(AgentEvent::EngineIdent(engine_name));
                    } else if packet.starts_with("[[[STATUS:") {
                        let status_msg = packet["[[[STATUS:".len()..packet.len() - 3].trim().to_string();
                        events.push(AgentEvent::StatusUpdate(status_msg));
                    } else if packet.starts_with("[[[OUT_OF_TOKEN:") {
                        let err_msg = packet["[[[OUT_OF_TOKEN:".len()..packet.len() - 3].trim().to_string();
                        events.push(AgentEvent::OutOfToken(err_msg));
                    } else {
                        events.push(AgentEvent::PalacePacket(packet.to_string()));
                    }

                    self.buffer.drain(..end);
                    continue;
                } else {
                    if start > 0 {
                        let text_before = self.buffer[..start].to_string();
                        events.push(AgentEvent::TextChunk(text_before));
                        self.buffer.drain(..start);
                    }
                    break;
                }
            } else {
                let len = self.buffer.len();
                let trailing_bracket_count = if self.buffer.ends_with("[[") {
                    2
                } else if self.buffer.ends_with('[') {
                    1
                } else {
                    0
                };

                let emit_len = len - trailing_bracket_count;
                if emit_len > 0 {
                    let emit_str = self.buffer[..emit_len].to_string();
                    events.push(AgentEvent::TextChunk(emit_str));
                    self.buffer.drain(..emit_len);
                }
                break;
            }
        }

        events
    }

    /// 刷新剩余尾部残留缓冲区
    pub fn flush(&mut self) -> Option<AgentEvent> {
        if !self.buffer.is_empty() {
            // [修复] 流在协议包中途被截断时，残留必然以协议头 "[[[" 起始。
            // 泄漏原始协议文本（如 "[[[ENGINE: Med"）会污染聊天界面，故丢弃。
            if self.buffer.starts_with("[[[") {
                self.buffer.clear();
                return None;
            }
            let leftover = std::mem::take(&mut self.buffer);
            Some(AgentEvent::TextChunk(leftover))
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decode_split_chunk_across_boundaries() {
        let mut decoder = ProtocolDecoder::new();
        // 分块 1：包含断裂的协议头
        let events1 = decoder.decode_chunk("正在执行查询...[[[ENGINE: Med");
        assert_eq!(events1.len(), 1);
        assert_eq!(events1[0], AgentEvent::TextChunk("正在执行查询...".to_string()));

        // 分块 2：补齐协议尾
        let events2 = decoder.decode_chunk("icalR1]]]结果已生成。");
        assert!(events2.iter().any(|e| matches!(e, AgentEvent::EngineIdent(name) if name == "MedicalR1")));
        assert!(events2.iter().any(|e| matches!(e, AgentEvent::TextChunk(txt) if txt == "结果已生成。")));
    }

    #[test]
    fn test_decode_resource_metric() {
        let mut decoder = new_decoder();
        let events = decoder.decode_chunk("完毕[[[RESOURCE:{'cost': 0.12, 'role': 'CHIEF_AUDITOR', 'prompt': 100, 'completion': 50}]]]");
        assert!(events.iter().any(|e| matches!(e, AgentEvent::ResourceMetric { cost, role, tokens } if *cost == 0.12 && role == "CHIEF_AUDITOR" && *tokens == 150)));
    }

    // --- 边界补充测试 ---

    fn new_decoder() -> ProtocolDecoder {
        ProtocolDecoder::new()
    }

    #[test]
    fn test_flush_leaks_incomplete_protocol_packet() {
        // 流被截断：协议包未闭合。flush 不得把原始协议文本泄漏给聊天界面
        let mut decoder = new_decoder();
        let events = decoder.decode_chunk("回答中...[[[ENGINE: Med");
        assert_eq!(events.len(), 1);
        assert!(matches!(events[0], AgentEvent::TextChunk(ref t) if t == "回答中..."));
        // flush 不应返回 "[[[ENGINE: Med" 这样的协议残留
        let tail = decoder.flush();
        assert!(
            !matches!(&tail, Some(AgentEvent::TextChunk(t)) if t.contains("[[[ENGINE")),
            "flush 泄漏了未闭合的协议报文: {:?}",
            tail
        );
    }

    #[test]
    fn test_flush_normal_text_tail_preserved() {
        // 尾部悬挂的 "[" 是被挂起等待协议头拼接的字面量，flush 应作为普通文本保留
        let mut decoder = new_decoder();
        let events = decoder.decode_chunk("数组结尾有一个[");
        assert!(matches!(events.as_slice(), [AgentEvent::TextChunk(t)] if t == "数组结尾有一个"));
        let tail = decoder.flush();
        assert!(
            matches!(&tail, Some(AgentEvent::TextChunk(t)) if t == "["),
            "普通文本尾部应保留: {:?}",
            tail
        );
    }

    #[test]
    fn test_decode_protocol_keyword_split_across_chunks() {
        // 协议关键字本身断裂："[[[STAT" + "US: X]]]"
        let mut decoder = new_decoder();
        let e1 = decoder.decode_chunk("前文[[[STAT");
        assert!(matches!(e1.as_slice(), [AgentEvent::TextChunk(t)] if t == "前文"));
        let e2 = decoder.decode_chunk("US: 物理取证中]]]后文");
        assert!(e2.iter().any(|e| matches!(e, AgentEvent::StatusUpdate(s) if s == "物理取证中")));
        assert!(e2.iter().any(|e| matches!(e, AgentEvent::TextChunk(t) if t == "后文")));
    }

    #[test]
    fn test_decode_plain_brackets_and_closing_before_opening() {
        // 文本中的 "]]]" 早于任何 "[[[" 出现，不应干扰解码
        let mut decoder = new_decoder();
        let events = decoder.decode_chunk("a]]]b[[[ENGINE: X]]]c");
        assert!(events.iter().any(|e| matches!(e, AgentEvent::TextChunk(t) if t.contains("a]]]b"))));
        assert!(events.iter().any(|e| matches!(e, AgentEvent::EngineIdent(n) if n == "X")));
        assert!(events.iter().any(|e| matches!(e, AgentEvent::TextChunk(t) if t == "c")));
    }

    #[test]
    fn test_decode_multibyte_unicode_boundaries() {
        // 中文多字节字符与协议标记混排，字节切片不得 panic 或截断字符
        let mut decoder = new_decoder();
        let events = decoder.decode_chunk("稽核完成度：85%[[[STATUS: 数据核查中]]]继续推演…");
        assert!(events.iter().any(|e| matches!(e, AgentEvent::TextChunk(t) if t.contains("稽核完成度：85%"))));
        assert!(events.iter().any(|e| matches!(e, AgentEvent::StatusUpdate(s) if s == "数据核查中")));
        assert!(events.iter().any(|e| matches!(e, AgentEvent::TextChunk(t) if t == "继续推演…")));
    }

    #[test]
    fn test_decode_malformed_resource_silently_dropped() {
        // [已知限制] 非法 JSON 的 RESOURCE 包被静默丢弃（不会误报成本），文档化该行为
        let mut decoder = new_decoder();
        let events = decoder.decode_chunk("x[[[RESOURCE:]]]y[[[RESOURCE:{cost: 未加引号}]]]z");
        assert!(!events.iter().any(|e| matches!(e, AgentEvent::ResourceMetric { .. })));
        // 前后普通文本仍应正常输出
        assert!(events.iter().any(|e| matches!(e, AgentEvent::TextChunk(t) if t == "x")));
    }

    #[test]
    fn test_decode_out_of_token_event() {
        let mut decoder = new_decoder();
        let events = decoder.decode_chunk("[[[OUT_OF_TOKEN: deepseek-v3]]]");
        assert!(events.iter().any(|e| matches!(e, AgentEvent::OutOfToken(s) if s == "deepseek-v3")));
    }

    #[test]
    fn test_decode_unknown_packet_routes_to_palace() {
        // 未知协议标记路由到 PalacePacket（记忆宫殿私有协议）
        let mut decoder = new_decoder();
        let events = decoder.decode_chunk("[[[PALACE_NODE:{\"id\":1}]]]");
        assert!(events.iter().any(|e| matches!(e, AgentEvent::PalacePacket(p) if p.contains("PALACE_NODE"))));
    }

    #[test]
    fn test_decode_empty_and_whitespace_chunks() {
        let mut decoder = new_decoder();
        assert!(decoder.decode_chunk("").is_empty());
        let events = decoder.decode_chunk("   ");
        assert!(matches!(events.as_slice(), [AgentEvent::TextChunk(t)] if t == "   "));
    }
}
