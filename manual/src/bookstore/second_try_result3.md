# Second Try - What Happened?

I thought I'd let Codex try to fix the problem. So I prompted:

> Running `cargo run -p bookstore_server` starts the process, but it hangs and doesn't do anything.

Interestingly, Codex claimed that everything worked and decided to add a redirect from `/` to `/admin` (notice that I didn't ask for that?).
It then revealed the actual cause: Codex had run `bookstore_server` while building it, and left a stray process running!

After the debugging round, it worked:

![](./bookstore2_login.png)

It correctly sent me to change the admin password (and curiously, changed theme?):

![](./bookstore2_login2.png)

I was able to edit authors, tags and books:

![](./bookstore2_ui.png)

So the admin system works! The user interface is a *disaster*, but it works.

We've learned a few lessons - mostly that the UI sucks, the Rust could still use a little improvement, but is mostly better. Before
we charge off to create even more rules, let's talk a bit about context windows.
