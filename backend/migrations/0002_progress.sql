-- Ids of modules can change. The former ones stay valid, see `formerly:` in the
-- content, so rows with them don't have to be updated.

CREATE TABLE finished_lesson (
    user INTEGER NOT NULL REFERENCES user ON DELETE CASCADE,
    module TEXT NOT NULL,
    lesson TEXT NOT NULL,
    at INTEGER NOT NULL DEFAULT (unixepoch()),
    PRIMARY KEY (user, module, lesson)
) STRICT;

-- Modules that someone says they already know.
CREATE TABLE known_module (
    user INTEGER NOT NULL REFERENCES user ON DELETE CASCADE,
    module TEXT NOT NULL,
    at INTEGER NOT NULL DEFAULT (unixepoch()),
    PRIMARY KEY (user, module)
) STRICT;
