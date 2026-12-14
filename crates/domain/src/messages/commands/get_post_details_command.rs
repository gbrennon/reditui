use crate::{PostId, SubredditName};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GetPostDetailsCommand {
    subreddit: SubredditName,
    post_id: PostId,
}

impl GetPostDetailsCommand {
    pub fn new(subreddit: SubredditName, post_id: PostId) -> Self {
        Self { subreddit, post_id }
    }

    pub fn subreddit(&self) -> &SubredditName {
        &self.subreddit
    }

    pub fn post_id(&self) -> &PostId {
        &self.post_id
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{PostId, SubredditName};

    #[test]
    fn constructs_from_subreddit_and_post_id() {
        let subreddit = SubredditName::new("rust".to_owned()).expect("valid subreddit");
        let post_id = PostId::new("abc123".to_owned()).expect("valid id");
        let command = GetPostDetailsCommand::new(subreddit.clone(), post_id.clone());

        assert_eq!(command.subreddit(), &subreddit);
        assert_eq!(command.post_id(), &post_id);
    }
}
