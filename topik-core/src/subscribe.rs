use super::syntax::TopicSyntax;

pub trait SubscribeBuilder: Send + 'static {
    fn build_pattern<S: TopicSyntax>(&self) -> String;
}
