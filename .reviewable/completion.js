// Custom review completion condition for Reviewable.
//
// The review is complete when all of the following hold:
//   1. Someone other than the author has approved the PR on GitHub.
//   2. Someone other than the author has written :lgtm: in a comment (Reviewable's Approve
//      button posts it to the main discussion).
//   3. Every file (including the Commits file) has been marked as reviewed at its latest
//      revision, by anyone. Unlike Reviewable's default, the author's own mark counts.
//   4. All discussions are resolved.
//
// A GitHub "Request changes" review does NOT block completion by itself; only unresolved
// discussions do. This avoids the case where a reviewer leaves a blocking comment, the author
// fixes it, the reviewer resolves it but never re-reviews, so their GitHub status stays
// "Request changes" even though nothing is outstanding.

// dependencies: lodash4

const pr = review.pullRequest;

const isAuthor = user => user.author || user.username === pr.author.username;
const isReviewer = user => !isAuthor(user) && !user.bot;

const approved = _.some(pr.sanctions, s => s.state === 'approved' && isReviewer(s));

// `sentiments` lists the emojis each user wrote in comments, anywhere in the review.
const lgtm = _.some(review.sentiments, s => _.includes(s.emojis, 'lgtm') && isReviewer(s));

// Count a file revision as reviewed if anyone marked it, author included. Setting `reviewed`
// on the revisions and returning `files` also makes Reviewable's file matrix show it that way.
const files = review.files.concat(review.systemFiles);
for (const file of files) {
  for (const revision of file.revisions) {
    revision.reviewed = revision.reviewers.length > 0;
  }
}
const numUnreviewedFiles = _.reject(files, file => _.last(file.revisions).reviewed).length;

const numUnresolvedDiscussions = review.summary.numUnresolvedDiscussions;

const problems = [];
if (!approved) problems.push('no approval');
if (!lgtm) problems.push('no :lgtm:');
if (numUnreviewedFiles) problems.push(plural(numUnreviewedFiles, 'unreviewed file'));
if (numUnresolvedDiscussions) {
  problems.push(plural(numUnresolvedDiscussions, 'unresolved discussion'));
}
const completed = problems.length === 0;

return {
  completed,
  description: completed ?
    'approved with :lgtm:, all files reviewed, all discussions resolved' : problems.join(', '),
  shortDescription: completed ? 'approved and reviewed' : problems.join(', '),
  files,
};

function plural(n, item) {
  return `${n} ${item}${n === 1 ? '' : 's'}`;
}
