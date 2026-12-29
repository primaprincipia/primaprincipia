-- Since when the reader is learning a module, or null if they aren't.

ALTER TABLE module_enrollment ADD COLUMN active_since INTEGER;
