-- Add migration script here
create table if not exists users (
	id serial primary key,
	first_name text not null,
	last_name text not null,
	email text not null unique,
	password text not null
)