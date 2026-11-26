# Global accounts and leaderboard setup

The game talks to a free [Supabase](https://supabase.com) project. Nothing secret is stored in this repo.

1. Create a Supabase project (free tier is fine).
2. **Authentication > Providers > Email**: keep Email on. For a quick start you can turn off "Confirm email"; otherwise players must click the link in their email first.
3. **SQL Editor**: paste and run the SQL below.
4. **Project Settings > API**: copy the **Project URL** and the **anon public** key.
5. In the app: Settings > Account > Open, or Career (briefcase) > Global. Paste the URL and anon key, then Save server.

Only ever use the **anon** key in the app. Never use the `service_role` key.

```sql
create table public.profiles (
  user_id uuid primary key references auth.users(id) on delete cascade,
  name text not null check (char_length(name) between 1 and 24),
  subs bigint not null default 0 check (subs between 0 and 100000000000),
  views bigint not null default 0 check (views between 0 and 100000000000),
  cash bigint not null default 0 check (cash between 0 and 100000000000),
  day int not null default 0,
  updated_at timestamptz not null default now()
);
alter table public.profiles enable row level security;
create policy "anyone can read the leaderboard" on public.profiles for select using (true);
create policy "insert own row" on public.profiles for insert with check (auth.uid() = user_id);
create policy "update own row" on public.profiles for update using (auth.uid() = user_id) with check (auth.uid() = user_id);
create policy "delete own row" on public.profiles for delete using (auth.uid() = user_id);
create index profiles_subs_idx on public.profiles (subs desc);
create index profiles_views_idx on public.profiles (views desc);

create table public.saves (
  user_id uuid primary key references auth.users(id) on delete cascade,
  data jsonb not null,
  updated_at timestamptz not null default now()
);
alter table public.saves enable row level security;
create policy "read own save" on public.saves for select using (auth.uid() = user_id);
create policy "insert own save" on public.saves for insert with check (auth.uid() = user_id);
create policy "update own save" on public.saves for update using (auth.uid() = user_id) with check (auth.uid() = user_id);
create policy "delete own save" on public.saves for delete using (auth.uid() = user_id);
```

## Notes
- Scores are reported by the app, and the game has a cheat panel, so the leaderboard is for fun, not a trusted ranking.
- Leaderboard names are public. Players choose whether to appear (Account > "Show me on the leaderboard").
- To remove a player completely, delete them under Authentication > Users in the dashboard. Their rows are removed automatically.

- Friends use the same `profiles` table (no extra SQL). A friend code is the player user id; the friends list is stored in the game save.

## Optional: slow down fake scores
This stops a leaderboard row from jumping absurdly in one day (run it in the SQL Editor):
```sql
create or replace function public.limit_profile_growth() returns trigger language plpgsql as $$
begin
  if tg_op = 'UPDATE' and new.subs > old.subs * 20 + 1000000 and now() - old.updated_at < interval '1 day' then
    raise exception 'score grew too fast';
  end if;
  return new;
end $$;
create trigger limit_growth before update on public.profiles
  for each row execute function public.limit_profile_growth();
```
The game also refuses to publish scores from a channel that used the cheat panel, and every save is signed so edited saves are rejected. No offline game can be fully tamper-proof, so treat the board as for fun.

## Account deletion and password reset
The app has "Delete my account and data" and "Forgot your password?". Both need a little setup:

1. **Delete account**: run this in the SQL Editor. Without it, the app still deletes the leaderboard row and cloud save, but the login itself stays until you remove it in Authentication > Users.
```sql
create or replace function public.delete_my_account() returns void
language plpgsql security definer set search_path = public, auth as $$
begin
  delete from auth.users where id = auth.uid();
end $$;
revoke all on function public.delete_my_account() from public, anon;
grant execute on function public.delete_my_account() to authenticated;
```
2. **Password reset by code** (works inside the app, no web page needed): in Authentication > Email Templates > "Reset Password", change the body to show the code, for example: `Your YouTube Sim reset code is {{ .Token }}`.

## Privacy
Google Play requires a privacy policy page for apps that collect an email address. Host one (a free GitHub Pages page works) that says what is stored: email and a hashed password, plus (only if the player opts in) channel name, subscribers, views, cash and day for the leaderboard, and an optional cloud save. Say players can delete everything in the app. The in-app Privacy card has a plain-language version of this. This is not legal advice.
