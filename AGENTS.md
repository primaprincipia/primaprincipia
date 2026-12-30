# Agents

Three modules with lessons, and placeholders for others. Needs
[cargo-leptos](https://github.com/leptos-rs/cargo-leptos) and the
`wasm32-unknown-unknown` target.

    just serve   # or: cargo leptos watch
    just test    # or: cargo test
    just setup   # once, installs Python packages and browsers for the checks
    just check   # everything that CI runs, `just check firefox` for one browser
    just image   # builds the container image and checks it, needs podman

- `content/<subject>/`: a subject, with a `subject.md`, its `courses/`, its
  `concepts/` and its `topics/`.
- `content/<subject>/topics/<topic>/<module>/`: a module, with a `module.md`,
  its lessons, an `exam.md` if it has one, and `files/` for download.
- `content/**/*.de.md`: translations, next to their originals.
- `content/interface.de.txt`: translations of all texts in the Rust code.
- `checks/`: starts the built server, opens its pages in real browsers, and runs
  the code from the lessons. `provider.py` stands in for GitHub and Google. New lessons are picked up automatically, but their
  quizzes and figures need their own checks. `image.sh` checks the container.
- `Containerfile`: the image, made from the finished release build.
- `.github/`: CI. Once everything passes on the main branch, it pushes the image
  to GHCR, and `deploy.sh` deploys it to Bunny Magic Containers.
- `docs/production.md`: where the site runs, how deployments work, and which
  settings matter. Read it before changing any of that.
- `docs/curriculum.md`: a draft of which modules and courses we want.
- `common/`: what the site, its build script and the server share.
  `catalog.rs` is how the content is organised, with the rules at the top. In
  `catalog/`, `settings.rs` lists what can be set at the top of each file, in
  YAML, `place.rs` says which file is about what, `read.rs` turns the files into a
  catalog, and `check.rs` makes sure that
  everything fits together.
- `backend/`: the server. `site.rs` says what is served where, and how long the
  CDN and browsers may keep it. `database.rs` connects to the database, and
  lists the changes to its tables, which are in `migrations/`. Locally it is
  `target/database.sqlite`. `accounts.rs` has all queries about accounts, and
  `login.rs` logs readers in with GitHub and Google, and answers requests about
  their account. `progress.rs` stores what they have finished and passed, and
  `plan.rs` what they have enrolled in. `activity.rs` works out from their dates
  what they did when, so there is no table for it. `cards.rs` stores how they
  answered their cards, and works out when each comes next. `schedule.rs` stores
  when they want to study, and works out which lessons that will be.
  `accounts_data.sql` collects everything about someone for the download.
- `frontend/`: the pages, built both for the server and for the browser.
  `build.rs` checks the content and embeds it into the server. In `src/`:
  - `lib.rs`: the document, and which page belongs to which path.
  - `account.rs`: who is logged in, the login page and the settings.
  - `language.rs`: the language of the page. Use `t("…")` for texts in the code.
  - `content.rs`: what each page shows, and how the browser loads that.
  - `assemble.rs`: puts together what each page shows, only on the server.
  - `parse.rs`: reads lessons, only on the server. The syntax for figures and
    quizzes is described at the top.
  - `lesson.rs`: lesson page. Figures sit beside the text, or within it on small
    screens.
  - `exam.rs`: the exam of a module.
  - `concept.rs`: concepts, and the box that explains them beside a link.
  - `figures/`: code, tables, terminals and interactive drawings.
  - `machine.rs`, `vm.rs`, `pipeline.rs`: the simulations behind them.
  - `pages.rs`: loads pages and shows them: landing page, subjects, topics,
    courses and modules.
  - `progress.rs`: finished lessons and passed exams, which belong to the account.
  - `profile.rs`: the reader's profile.
  - `activity.rs`: what they have done, as a map of the year and a list.
  - `cards.rs`: reviewing cards.
  - `schedule.rs`: the reader's study times, and the lessons planned for them.
  - `plan.rs`: the reader's plan, and the page to enroll in something.
- `frontend/css/`: the styles, see below. `main.css` lists the files.
- `frontend/assets/`: fonts, icons, and the logo in the header, which CSS
  colours.
- `logo/`: the original logo files, in all variants.

Text should make sense with figures in either place, so it never refers to "the
right".

## Design decisions

What we agreed on, and why. These can change, but not by accident.

### Audience and tone

- Written for adults, beginner to intermediate. Plain language, never childish.
- Finished lessons go into as much detail as a good textbook. Prototypes may
  leave things out.
- Practical work uses assembly, C, Rust, Bash and possibly Python.
  JavaScript is only for the web, where nothing replaces it.

### Structure

- Subject → topic → module → lesson. A module is about a chapter, a lesson is
  one sitting.
- Each module has a home in one topic, and others can list it too.
- A module has a stable `id:`, such as `cs-base-shell`: short names of its subject
  and topic, and its own. It is only used internally: dependencies, courses, links
  and saved progress use it, so folders and paths can change without breaking
  them. If a module moves to another topic, it can keep its id.
- A module without lessons lists what it will teach, as in `docs/curriculum.md`.
- Dependencies are between modules, not lessons. `needs` is for what a module
  uses without explaining, `helps` for what only deepens the understanding.
  Nothing is locked: readers can skip what they know.
- Topics are the library, courses are guided selections from it. Topics stay
  broad and few enough to see at a glance where to look. One with only one or two
  modules is rarely worth it. A course belongs to one subject, but can use modules
  from any.
- A course lists its modules in the order in which to learn them, also what the
  main ones need. Optional ones are part of that list, and say why to take them.
  The build warns about a wrong order.
- A course can build on others, and then doesn't repeat what is required there.
  Everything that its modules need has to be in it or in one of these, or the build
  fails. So no course grows without anyone noticing.
- Each lesson says how many minutes it takes, including the quiz.
- Practical lessons belong to the module they practise, not to a separate
  section.
- Each lesson ends with a quiz, and passing it marks the lesson as done, for
  readers with an account.
- A module can end with an exam, and then only passing that makes it done. Its
  questions combine several lessons and don't repeat the quizzes. There are more
  than an attempt needs, best about 20, so that each attempt differs.
- An exam has 10 questions without hints, and 8 right answers pass. Afterwards,
  wrong ones lead to their lesson, but don't show the right answer. Anyone can
  take it at any time, without the lessons, and as often as they like.
- Cards are what readers review at growing intervals: quiz questions with a
  `card:` id, and others that only appear in reviews. A good card asks for
  something worth remembering, not for the result of one example. Exam questions
  never become cards.
- The id of a card is permanent and unique across all subjects, since answers are
  saved with it. Start it with the subject matter, such as `shell-wc`.
- Readers get the cards of every lesson they have finished, the first time on the
  day after. FSRS decides when a card comes back, and a wrong answer brings it
  back the next day. Within a session, wrong ones are repeated once, but only the
  first answer of a day counts.
- At most 20 cards a day, so that reviewing never becomes a chore. Days are those
  of the reader's time zone.
- The schedule only contains lessons of active modules. Readers choose when they
  want to study each week, and each lesson gets its own time within that. We don't
  store it, but work it out each time, so a missed lesson simply moves on.
- Each study time is for one module, and then it's the turn of the one that they
  haven't worked on for longest. If a module runs out, the next one fills the rest.
- A module waits for active ones that it builds on. If something it needs isn't
  active, the reader has decided to go without.
- Times are those on the reader's clock, in the time zone that they saved, also
  when they travel or the clocks change.
- We store the answers, and not when a card is due. That is worked out each time,
  so the method can change without losing anything.
- The browser checks quizzes and exams, so passing proves nothing to others. That
  would have to change before we give out certificates.
- Broken content fails the build: unknown ids, circular dependencies, dead
  links, unlisted files.

The computer science modules come from `docs/curriculum.md`. Most have no lessons
yet, and those of the other subjects are placeholders.

### Lessons

- Text and visuals carry equal weight. Almost every passage has a figure that
  belongs to it.
- Text on the left, and the figure for the current passage on the right. We
  tried putting the figure at the centre with short captions, but that left too
  little room for text.
- Walking through code with highlighted lines works well, so use it often.
- Animations show a change of state, and aren't decoration. A simulation
  produces a list of snapshots, and CSS transitions animate between them. There
  is no animation library.
- Small screens have to be readable, but aren't the focus.

### Concepts

- A concept is one idea, explained briefly on a page of its own. Any text can link to
  it, so that readers can look up what they have forgotten, and lessons don't have to
  explain it again.
- Its first paragraph is the short version, which makes sense on its own. A box shows
  it when the pointer rests on a link or the keyboard reaches one. On touch screens
  and without JavaScript, the link just leads to the page.
- Lessons say which concepts they introduce. Several can introduce the same one, each
  in its own depth, and the concept lists them in the order in which to learn them.
- Ids are unique across all subjects. A concept doesn't need a lesson yet.

### Languages

- English is the original. A missing translation falls back to it, so a
  language can grow lesson by lesson.
- Every path starts with the language, so that one address always shows the same
  page. Only `/` has none, and leads to the reader's own language: their choice,
  or else that of the browser. The account keeps that choice, and logging in
  brings it to the next browser.
- Translations only contain texts. Ids, code, terminals and drawings come from
  the original, so they can't drift apart.
- Each translation records the version of the original it was made from, and
  the build warns when the original has changed.
- German says "du". Technical terms are introduced with both names, for example
  "Standardausgabe (*standard output*)". Commands and code stay in English.

### Technology

- Rust and Leptos. Lessons are Markdown, so writing one needs no Rust unless it
  needs a new kind of figure.
- An Axum server renders all pages, and the same code then takes over in the
  browser. A CDN in front of it answers most requests.
- So that the CDN can keep them, pages are the same for everyone. Anything that
  depends on the reader, such as progress, is added in the browser. Only `/`
  differs, and is never kept.
- Content stays on the server. The first page comes with what it shows, and for
  others the browser asks for `/content` followed by the path of the page, once
  the pointer reaches a link. Otherwise every reader would download all lessons,
  and again after each change to a text.
- What a request is about goes into the path, never the query string, because
  the CDN ignores that. This rules out Leptos server functions for anything that
  the CDN should keep.
- The database is Bunny Database, which speaks libSQL, and a file everywhere
  else. We write plain SQL, without an ORM. Lessons work without the database.
- Accounts belong to us, and GitHub and Google only say who someone is. An
  account can have several logins. If someone comes with a new login and the
  email address of an existing account, they have to log in the old way first,
  because an address alone should let nobody in.
- Readers can download everything we store about them, and delete their account
  so that nothing of it is left. Every table with something about them has a
  column `user` with `ON DELETE CASCADE`, and is part of the download.
- Lessons can be read without JavaScript, with the figures within the text.
- Progress is stored in the account, and nowhere else. Without one, lessons and
  quizzes work the same, but nothing is marked as done.
- A module has one state: done, skipped, active, enrolled or none. If several
  apply, the first one counts.
- Active is what the reader is learning now. Only they decide that, finishing a
  lesson doesn't. It has to be in their plan, and there is no limit. The plan
  shows active modules first, with their next lesson.
- Skipped is never shown as done, but isn't in the way either: it isn't suggested
  as next, and nothing waits for it. There is no "I know this", because nobody
  could check it. Whoever knows something can take the exam, or answer the quizzes.
- Enrolling in a course or a module puts it into the reader's plan. A page shows
  all modules in the order in which to learn them, where required ones can be
  skipped and optional ones added. Nothing is saved before the reader confirms.
- If a course builds on others, enrolling in it only adds the modules that it
  needs from them, and not these courses.
- Unenrolling asks which modules to remove too, if they are only in the plan
  because of that. Active ones stay unless the reader ticks them, and those that
  the reader picked or that something else needs aren't up for removal.
- `/en/profile/plan` lists every module, the same for everyone, and the browser
  only shows those in the plan.
- URLs follow the folders: `/en/<subject>`, `/en/<subject>/<topic>`,
  `/en/<subject>/<topic>/<module>`,
  `/en/<subject>/<topic>/<module>/<lesson>`, `/en/<subject>/courses/<course>` and
  `/en/<subject>/concepts/<concept>`. `/en/login`,
  `/en/profile` and everything below it are about the account: `settings`,
  `plan`, `schedule`, `activity` and `cards`.
- The profile is where readers find everything that is theirs, and their name in
  the header leads there. Each part is a short version of its own page, and its
  heading leads to that.
- `/en/module/<id>` and `/en/module/<id>/<lesson>` lead to the current path. Use
  them for links that have to last, such as in emails.
- Downloads are at `/files/<id>/<file>`, without a language.

### Styles

- Plain CSS. Nesting, variables and layers are built into browsers, so there is
  no SASS and there are no generated class names.
- `design.css` has all colours, fonts, sizes and spacing. Changing the design
  starts there, and other files take their values from it.
- One component, one file, one root class. Everything else is nested inside it,
  so that short names such as `.on` can't affect other components.
- Layers decide what wins: base, components, figures, pages. Text of lessons is
  in the base layer, because figures and quizzes sit within it. No
  `!important`, except to turn off motion.
- One property per line. Each file starts with what it styles, and odd rules
  say why they are there.
- Source Serif 4 for everything that is read as prose, on any page. Manrope for
  headings, menus, buttons, labels and short remarks. Source Code Pro for code.
  The site serves them itself, so that no other server learns who reads it.
- Two colours have a meaning. The accent is what is current, done or explained,
  and in figures the first of two things. The contrast is the second of them,
  or something that went wrong.

### Licences

- Content can be adapted from sources with a compatible licence. Each lesson
  names its licence, its source and what was changed.
- Licences are per lesson, because some don't mix: never combine CC BY-SA and
  CC BY-NC-SA material in the same lesson.
- Correct mistakes found in a source, and say so under `changes:`.
