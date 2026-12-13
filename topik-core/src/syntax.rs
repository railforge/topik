pub trait TopicSyntax: Send + Sync + 'static {
    const SEPARATOR: char;
    const SINGLE_WILDCARD: &'static str;
    const MULTI_WILDCARD: &'static str;
}
