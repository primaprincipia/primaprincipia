-- Everything that we store about one reader, as JSON for them to download. Each
-- table is a list with its own name. Only the hashes of sessions are left out,
-- because they are of no use to anyone else.

SELECT json_object(
    'name', name,
    'email', email,
    'language', language,
    'time_zone', time_zone,
    'created_at', strftime('%Y-%m-%dT%H:%M:%SZ', created_at, 'unixepoch'),
    'login', (
        SELECT json_group_array(json_object(
            'provider', provider,
            'subject', subject,
            'created_at', strftime('%Y-%m-%dT%H:%M:%SZ', created_at, 'unixepoch')
        ))
        FROM (SELECT * FROM login WHERE user = ?1 ORDER BY created_at)
    ),
    'session', (
        SELECT json_group_array(json_object(
            'created_at', strftime('%Y-%m-%dT%H:%M:%SZ', created_at, 'unixepoch'),
            'valid_until', strftime('%Y-%m-%dT%H:%M:%SZ', valid_until, 'unixepoch')
        ))
        FROM (SELECT * FROM session WHERE user = ?1 ORDER BY created_at)
    ),
    'finished_lesson', (
        SELECT json_group_array(json_object(
            'module', module,
            'lesson', lesson,
            'at', strftime('%Y-%m-%dT%H:%M:%SZ', at, 'unixepoch')
        ))
        FROM (SELECT * FROM finished_lesson WHERE user = ?1 ORDER BY at)
    ),
    'known_module', (
        SELECT json_group_array(json_object(
            'module', module,
            'at', strftime('%Y-%m-%dT%H:%M:%SZ', at, 'unixepoch')
        ))
        FROM (SELECT * FROM known_module WHERE user = ?1 ORDER BY at)
    ),
    'passed_exam', (
        SELECT json_group_array(json_object(
            'module', module,
            'at', strftime('%Y-%m-%dT%H:%M:%SZ', at, 'unixepoch'),
            'correct', correct,
            'questions', questions
        ))
        FROM (SELECT * FROM passed_exam WHERE user = ?1 ORDER BY at)
    ),
    'card_answer', (
        SELECT json_group_array(json_object(
            'card', card,
            'at', strftime('%Y-%m-%dT%H:%M:%SZ', at, 'unixepoch'),
            'correct', correct
        ))
        FROM (SELECT * FROM card_answer WHERE user = ?1 ORDER BY at)
    ),
    'study_time', (
        SELECT json_group_array(json_object(
            'weekday', weekday,
            'starts', printf('%02d:%02d', starts / 60, starts % 60),
            'ends', printf('%02d:%02d', ends / 60, ends % 60)
        ))
        FROM (SELECT * FROM study_time WHERE user = ?1 ORDER BY weekday, starts)
    ),
    'course_enrollment', (
        SELECT json_group_array(json_object(
            'course', course,
            'at', strftime('%Y-%m-%dT%H:%M:%SZ', at, 'unixepoch')
        ))
        FROM (SELECT * FROM course_enrollment WHERE user = ?1 ORDER BY at)
    ),
    'module_enrollment', (
        SELECT json_group_array(json_object(
            'module', module,
            'at', strftime('%Y-%m-%dT%H:%M:%SZ', at, 'unixepoch'),
            'explicit', explicit,
            'active_since', strftime('%Y-%m-%dT%H:%M:%SZ', active_since, 'unixepoch')
        ))
        FROM (SELECT * FROM module_enrollment WHERE user = ?1 ORDER BY at)
    )
)
FROM user
WHERE id = ?1
