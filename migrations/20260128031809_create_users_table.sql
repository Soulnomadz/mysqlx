create table public.users (
  id BIGSERIAL PRIMARY KEY,
  username varchar(50) not null unique,
  password varchar(255) not null,
  created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP,
  updated_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP
);

