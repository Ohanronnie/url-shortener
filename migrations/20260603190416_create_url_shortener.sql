-- Add migration script here
alter table UrlMappings 
	add column user_id INTEGER NOT NULL REFERENCES users(id)
