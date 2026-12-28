-- Times are in seconds since 1970.

CREATE TABLE user (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    -- Only if the provider has checked it.
    email TEXT UNIQUE COLLATE NOCASE,
    created_at INTEGER NOT NULL DEFAULT (unixepoch())
) STRICT;

-- An account can have several, such as one with GitHub and one with Google.
CREATE TABLE login (
    provider TEXT NOT NULL,
    -- The provider's own id for the person. Names and addresses can change.
    subject TEXT NOT NULL,
    user INTEGER NOT NULL REFERENCES user ON DELETE CASCADE,
    created_at INTEGER NOT NULL DEFAULT (unixepoch()),
    PRIMARY KEY (provider, subject)
) STRICT;

CREATE INDEX login_user ON login (user);

CREATE TABLE session (
    -- Only a hash, so that a copy of the database lets nobody in.
    token_hash BLOB PRIMARY KEY,
    user INTEGER NOT NULL REFERENCES user ON DELETE CASCADE,
    created_at INTEGER NOT NULL DEFAULT (unixepoch()),
    valid_until INTEGER NOT NULL
) STRICT;

CREATE INDEX session_user ON session (user);
