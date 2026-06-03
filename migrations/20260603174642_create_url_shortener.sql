-- Add migration script here
create table if not exists UrlMappings (
	id text not null,
	url text not null
)