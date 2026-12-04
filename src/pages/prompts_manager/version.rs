//! Value Object: PromptVersion
//!
//! Encapsulates semantic versioning for Prompt templates, replacing primitive
//! string obsession with safe parsing, display, and increment operations.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PromptVersion {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
    pub raw_suffix: Option<String>,
}

impl PromptVersion {
    /// Parse a version string such as "1.0.0", "v1.2.3", or custom strings.
    pub fn parse(s: &str) -> Self {
        let clean = s.trim();
        // [Bug 修复] 仅剥离单个 v/V 前缀且必须紧跟数字：
        // 旧实现 trim_start_matches('v') 会吞掉任意数量的 v，且不识别大写 V，
        // 导致 "V2.0.1" 主版本号被静默篡改为 1
        let clean = if clean.len() > 1
            && matches!(clean.starts_with('v') || clean.starts_with('V'), true)
            && clean[1..].starts_with(|c: char| c.is_ascii_digit())
        {
            &clean[1..]
        } else {
            clean
        };
        let parts: Vec<&str> = clean.split('.').collect();

        // [Bug 修复] 任一段数字解析失败时回退为自定义后缀版本（保留原文），
        // 避免 "1.0.0-beta" 的 patch 段被静默归零丢失 "-beta" 信息
        let fallback = || Self {
            major: 1,
            minor: 0,
            patch: 0,
            raw_suffix: if clean.is_empty() {
                None
            } else {
                Some(clean.to_string())
            },
        };

        match parts.as_slice() {
            [major, minor, patch] => {
                match (
                    major.parse::<u32>(),
                    minor.parse::<u32>(),
                    patch.parse::<u32>(),
                ) {
                    (Ok(maj), Ok(min), Ok(pat)) => Self {
                        major: maj,
                        minor: min,
                        patch: pat,
                        raw_suffix: None,
                    },
                    _ => fallback(),
                }
            }
            [major, minor] => match (major.parse::<u32>(), minor.parse::<u32>()) {
                (Ok(maj), Ok(min)) => Self {
                    major: maj,
                    minor: min,
                    patch: 0,
                    raw_suffix: None,
                },
                _ => fallback(),
            },
            _ => fallback(),
        }
    }

    /// Automatically suggest next patch bump: 1.0.0 -> 1.0.1
    pub fn bump_patch(&self) -> Self {
        if let Some(ref suffix) = self.raw_suffix {
            Self {
                major: 1,
                minor: 0,
                patch: 1,
                raw_suffix: Some(format!("{}.1", suffix)),
            }
        } else {
            Self {
                major: self.major,
                minor: self.minor,
                patch: self.patch + 1,
                raw_suffix: None,
            }
        }
    }

    /// Display string: e.g. "1.0.1"
    pub fn to_version_string(&self) -> String {
        if let Some(ref suffix) = self.raw_suffix {
            suffix.clone()
        } else {
            format!("{}.{}.{}", self.major, self.minor, self.patch)
        }
    }
}

impl std::fmt::Display for PromptVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_version_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_semver_parse_and_bump() {
        let v = PromptVersion::parse("1.0.0");
        assert_eq!(v.major, 1);
        assert_eq!(v.minor, 0);
        assert_eq!(v.patch, 0);
        assert_eq!(v.bump_patch().to_version_string(), "1.0.1");

        let v2 = PromptVersion::parse("v2.4.15");
        assert_eq!(v2.bump_patch().to_version_string(), "2.4.16");
    }

    #[test]
    fn test_partial_version_parse() {
        let v = PromptVersion::parse("2.1");
        assert_eq!(v.major, 2);
        assert_eq!(v.minor, 1);
        assert_eq!(v.patch, 0);
        assert_eq!(v.bump_patch().to_version_string(), "2.1.1");
    }

    #[test]
    fn test_fallback_custom_version() {
        let v = PromptVersion::parse("custom-draft");
        assert_eq!(v.bump_patch().to_version_string(), "custom-draft.1");
    }

    // --- 边界补充测试 ---

    #[test]
    fn test_uppercase_v_prefix_major_not_lost() {
        // [Bug] "V2.0.1" 旧实现因 trim_start_matches('v') 只匹配小写，
        // 导致 "V2" 解析失败降级为 major=1，主版本号被静默篡改
        let v = PromptVersion::parse("V2.0.1");
        assert_eq!(v.major, 2, "大写 V 前缀的主版本号不得丢失");
        assert_eq!(v.minor, 0);
        assert_eq!(v.patch, 1);
        assert_eq!(v.bump_patch().to_version_string(), "2.0.2");
    }

    #[test]
    fn test_prerelease_suffix_preserved() {
        // [Bug] "1.0.0-beta" 旧实现把 "0-beta" 解析失败后静默归零，后缀信息丢失
        let v = PromptVersion::parse("1.0.0-beta");
        assert_eq!(v.to_version_string(), "1.0.0-beta", "预发布后缀不得被静默丢弃");
        // 递增基于后缀字符串，与 custom-draft 行为一致
        assert_eq!(v.bump_patch().to_version_string(), "1.0.0-beta.1");
    }

    #[test]
    fn test_empty_string_falls_back() {
        let v = PromptVersion::parse("");
        assert_eq!(v.to_version_string(), "1.0.0");
    }

    #[test]
    fn test_whitespace_only_falls_back() {
        let v = PromptVersion::parse("   ");
        assert_eq!(v.to_version_string(), "1.0.0");
    }

    #[test]
    fn test_whitespace_trimmed() {
        let v = PromptVersion::parse("  3.2.1  ");
        assert_eq!(v.to_version_string(), "3.2.1");
    }

    #[test]
    fn test_zero_version_preserved() {
        let v = PromptVersion::parse("0.0.0");
        assert_eq!(v.to_version_string(), "0.0.0");
        assert_eq!(v.bump_patch().to_version_string(), "0.0.1");
    }

    #[test]
    fn test_numeric_out_of_range_falls_back_to_suffix() {
        // 超出 u32 范围的段解析失败 → 整体走自定义后缀回退，不得静默归零
        let v = PromptVersion::parse("1.0.99999999999");
        assert_eq!(v.to_version_string(), "1.0.99999999999");
    }
}
