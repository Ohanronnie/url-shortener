-- Add migration script here
alter table UrlMappings 
  add constraint url_id_unique unique (id)