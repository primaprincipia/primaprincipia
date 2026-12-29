-- What readers have enrolled in. Ids of modules can be former ones, as in the
-- progress.

CREATE TABLE course_enrollment (
    user INTEGER NOT NULL REFERENCES user ON DELETE CASCADE,
    course TEXT NOT NULL,
    at INTEGER NOT NULL DEFAULT (unixepoch()),
    PRIMARY KEY (user, course)
) STRICT;

CREATE TABLE module_enrollment (
    user INTEGER NOT NULL REFERENCES user ON DELETE CASCADE,
    module TEXT NOT NULL,
    at INTEGER NOT NULL DEFAULT (unixepoch()),
    -- 1 if the reader picked it, 0 if a course or another module needs it.
    explicit INTEGER NOT NULL,
    PRIMARY KEY (user, module)
) STRICT;
