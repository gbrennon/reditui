use crate::{DomainValidationError, ListingCursor, SubredditName};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ListNewPostsCommand {
    subreddit: SubredditName,
    limit: u16,
    after: Option<ListingCursor>,
}

impl ListNewPostsCommand {
    pub const MAX_LIMIT: u16 = 100;

    pub fn new(
        subreddit: SubredditName,
        limit: u16,
        after: Option<ListingCursor>,
    ) -> Result<Self, DomainValidationError> {
        if limit == 0 {
            return Err(DomainValidationError::new(
                "a post listing limit must be greater than zero",
            ));
        }

        if limit > Self::MAX_LIMIT {
            return Err(DomainValidationError::new(
                "a post listing limit must not exceed 100",
            ));
        }

        Ok(Self {
            subreddit,
            limit,
            after,
        })
    }

    pub fn subreddit(&self) -> &SubredditName {
        &self.subreddit
    }

    pub fn limit(&self) -> u16 {
        self.limit
    }

    pub fn after(&self) -> Option<&ListingCursor> {
        self.after.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ListingCursor, SubredditName};

    #[test]
    fn constructs_with_subreddit_limit_and_cursor() {
        let subreddit = SubredditName::new("rust".to_owned()).expect("valid subreddit");
        let cursor = ListingCursor::new("after".to_owned()).expect("valid cursor");
        let command = ListNewPostsCommand::new(subreddit.clone(), 25, Some(cursor.clone()))
            .expect("valid command");

        assert_eq!(command.subreddit(), &subreddit);
        assert_eq!(command.limit(), 25);
        assert_eq!(command.after(), Some(&cursor));
    }

    #[test]
    fn rejects_zero_and_limits_above_reddit_maximum() {
        let subreddit = SubredditName::new("rust".to_owned()).expect("valid subreddit");

        assert!(ListNewPostsCommand::new(subreddit.clone(), 0, None).is_err());
        assert!(ListNewPostsCommand::new(subreddit, 101, None).is_err());
    }
}
