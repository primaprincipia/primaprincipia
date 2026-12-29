-- The first time that someone passed the exam of a module. Ids of modules can be
-- former ones, as in the progress.

CREATE TABLE passed_exam (
    user INTEGER NOT NULL REFERENCES user ON DELETE CASCADE,
    module TEXT NOT NULL,
    at INTEGER NOT NULL DEFAULT (unixepoch()),
    -- How many answers were right, out of how many questions.
    correct INTEGER NOT NULL,
    questions INTEGER NOT NULL,
    PRIMARY KEY (user, module)
) STRICT;
