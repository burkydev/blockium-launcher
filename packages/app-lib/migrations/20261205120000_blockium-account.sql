-- Blockium account signed in through the website's Discord flow.
-- Single row (id = 1): the launcher keeps one account at a time.
CREATE TABLE blockium_account (
	id INTEGER NOT NULL PRIMARY KEY CHECK (id = 1),
	token TEXT NOT NULL,
	expires INTEGER NOT NULL,
	account TEXT NOT NULL,
	updated_at INTEGER NOT NULL DEFAULT (unixepoch())
);
