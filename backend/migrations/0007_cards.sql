-- How readers answered their cards. When a card comes next is worked out from
-- this. Ids of cards are the same in every module and language.

CREATE TABLE card_answer (
    user INTEGER NOT NULL REFERENCES user ON DELETE CASCADE,
    card TEXT NOT NULL,
    at INTEGER NOT NULL DEFAULT (unixepoch()),
    correct INTEGER NOT NULL,
    PRIMARY KEY (user, card, at)
) STRICT;
