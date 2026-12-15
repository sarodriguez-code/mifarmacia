-- MiFarmacia: copia en la nube de los ajustes del tutor y las rutas.
-- Se ejecuta una vez en Supabase (SQL Editor). Se puede volver a ejecutar sin problema.
--
-- Qué NO se guarda aquí:
--   * Las fotos de los hitos: viven solo en el dispositivo (IndexedDB).
--   * El PIN del tutor: es un bloqueo local de 4 dígitos, no se sube.

create table if not exists public.personas (
  id         uuid primary key default gen_random_uuid(),
  tutor_id   uuid not null unique references auth.users (id) on delete cascade,
  ajustes    jsonb not null default '{}'::jsonb,
  rutas      jsonb not null default '{}'::jsonb,
  updated_at timestamptz not null default now(),
  constraint ajustes_es_objeto check (jsonb_typeof(ajustes) = 'object'),
  constraint rutas_es_objeto   check (jsonb_typeof(rutas) = 'object'),
  -- Evita guardar documentos enormes por error.
  constraint ajustes_tamano    check (pg_column_size(ajustes) < 200000),
  constraint rutas_tamano      check (pg_column_size(rutas) < 200000)
);

-- Cada tutor solo puede ver y tocar su propia fila.
alter table public.personas enable row level security;

drop policy if exists "personas_select_propia" on public.personas;
drop policy if exists "personas_insert_propia" on public.personas;
drop policy if exists "personas_update_propia" on public.personas;
drop policy if exists "personas_delete_propia" on public.personas;

create policy "personas_select_propia" on public.personas
  for select to authenticated using (tutor_id = (select auth.uid()));
create policy "personas_insert_propia" on public.personas
  for insert to authenticated with check (tutor_id = (select auth.uid()));
create policy "personas_update_propia" on public.personas
  for update to authenticated
  using (tutor_id = (select auth.uid()))
  with check (tutor_id = (select auth.uid()));
create policy "personas_delete_propia" on public.personas
  for delete to authenticated using (tutor_id = (select auth.uid()));

-- Sin sesión iniciada no hay acceso a nada.
revoke all on public.personas from anon;
grant select, insert, update, delete on public.personas to authenticated;

-- La fecha de modificación la pone el servidor, no el móvil (los relojes pueden estar mal).
create or replace function public.poner_updated_at()
returns trigger
language plpgsql
set search_path = ''
as $$
begin
  new.updated_at := now();
  return new;
end;
$$;

drop trigger if exists personas_updated_at on public.personas;
create trigger personas_updated_at
  before insert or update on public.personas
  for each row execute function public.poner_updated_at();

-- Derecho de supresión: el tutor puede borrar su cuenta y todos sus datos desde la app.
create or replace function public.borrar_mi_cuenta()
returns void
language sql
security definer
set search_path = ''
as $$
  delete from auth.users where id = (select auth.uid());
$$;

revoke all on function public.borrar_mi_cuenta() from public, anon;
grant execute on function public.borrar_mi_cuenta() to authenticated;
