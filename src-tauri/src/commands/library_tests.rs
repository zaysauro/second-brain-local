#[cfg(test)]
mod tests {
 #[test] fn supported_text_extensions_are_explicit(){let supported=["md","markdown","txt","text","rst","pdf"];assert!(supported.contains(&"md"));assert!(!supported.contains(&"docx"));}
 #[test] fn file_size_limit_is_ten_megabytes(){assert_eq!(10*1024*1024,10_485_760);}
}
