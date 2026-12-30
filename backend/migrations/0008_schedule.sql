-- When readers want to study, in their own time zone. The lessons for these
-- times are worked out, so they aren't stored.

CREATE TABLE study_time (
    user INTEGER NOT NULL REFERENCES user ON DELETE CASCADE,
    -- From 1 for Monday to 7 for Sunday
    weekday INTEGER NOT NULL,
    -- In minutes after midnight
    starts INTEGER NOT NULL,
    ends INTEGER NOT NULL,
    PRIMARY KEY (user, weekday, starts)
) STRICT;

-- Such as "Europe/Berlin". Empty until they enter a time to study.
ALTER TABLE user ADD COLUMN time_zone TEXT;
