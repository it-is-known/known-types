// This is free and unencumbered software released into the public domain.

pub use known_types::id::ParseIdError;

/// The ID of a GitHub account, a user or an organization.
///
/// A positive integer, as GitHub's [REST API][rest] gives it in `id`, such
/// as 583231 for [`octocat`]. Its [GraphQL API][graphql] gives the account a
/// `node_id` string instead, which encodes this ID, as `MDQ6VXNlcjU4MzIzMQ==`
/// is Base64 for `04:User583231`, and which this type doesn't take.
///
/// ```
/// use known_types_github::GithubId;
///
/// let octocat: GithubId = "583231".parse()?;
/// assert_eq!(octocat.get(), 583231);
/// assert!("MDQ6VXNlcjU4MzIzMQ==".parse::<GithubId>().is_err());
/// # Ok::<(), known_types_github::ParseIdError>(())
/// ```
///
/// See the [shared ID contract](known_types::id) for conversion and
/// integration behavior. With `async-graphql`, the scalar is named `GithubId`.
///
/// [`octocat`]: https://api.github.com/users/octocat
/// [rest]: https://docs.github.com/en/rest/users/users#get-a-user
/// [graphql]: https://docs.github.com/en/graphql/guides/using-global-node-ids
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct GithubId(core::num::NonZeroI64);

known_types::impl_integer_id!(GithubId, "GithubId");
