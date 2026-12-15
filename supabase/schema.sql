-- MiFarmacia: datos de cada paciente en la nube, con tutores vinculados.
-- Se ejecuta en Supabase (SQL Editor). Se puede volver a ejecutar sin problema, también
-- sobre la versión anterior (una sola cuenta de tutor con una sola ficha).
--
-- Modelo
--   * Cada paciente tiene su propia cuenta (auth.users) y una ficha en `personas`.
--   * Un tutor tiene su propia cuenta y se vincula a varios pacientes con un código de un
--     solo uso que genera el paciente (`vinculos`).
--   * El paciente y sus tutores vinculados pueden leer y editar la ficha.
--
-- Qué NO se guarda aquí:
--   * Las fotos de los hitos: viven solo en el dispositivo del paciente (IndexedDB).
--   * El PIN del modo tutor: es un bloqueo local de 4 dígitos.

-- ───────────────────────── Fichas de los pacientes ─────────────────────────

create table if not exists public.personas (
  id         uuid primary key default gen_random_uuid(),
  usuario_id uuid not null unique references auth.users (id) on delete cascade,
  ajustes    jsonb not null default '{}'::jsonb,
  rutas      jsonb not null default '{}'::jsonb,
  updated_at timestamptz not null default now(),
  constraint ajustes_es_objeto check (jsonb_typeof(ajustes) = 'object'),
  constraint rutas_es_objeto   check (jsonb_typeof(rutas) = 'object'),
  -- Evita guardar documentos enormes por error.
  constraint ajustes_tamano    check (pg_column_size(ajustes) < 200000),
  constraint rutas_tamano      check (pg_column_size(rutas) < 200000)
);

-- Versión anterior: la columna se llamaba tutor_id (la cuenta era la del tutor).
do $$
begin
  if exists (
    select 1 from information_schema.columns
    where table_schema = 'public' and table_name = 'personas' and column_name = 'tutor_id'
  ) then
    alter table public.personas rename column tutor_id to usuario_id;
  end if;
end;
$$;

-- ───────────────────────── Vínculos tutor ↔ paciente ─────────────────────────

create table if not exists public.vinculos (
  persona_id uuid not null references public.personas (id) on delete cascade,
  tutor_id   uuid not null references auth.users (id) on delete cascade,
  creado     timestamptz not null default now(),
  primary key (persona_id, tutor_id)
);
create index if not exists vinculos_tutor_idx on public.vinculos (tutor_id);

-- Códigos de vinculación: se guarda solo el resumen (hash), nunca el código.
create table if not exists public.codigos_vinculo (
  persona_id  uuid primary key references public.personas (id) on delete cascade,
  codigo_hash text not null unique,
  expira      timestamptz not null
);

-- Intentos fallidos de canjear un código, para que no se pueda adivinar por fuerza bruta.
create table if not exists public.intentos_vinculo (
  usuario_id uuid not null references auth.users (id) on delete cascade,
  creado     timestamptz not null default now()
);
create index if not exists intentos_vinculo_idx on public.intentos_vinculo (usuario_id, creado);

-- ───────────────────────── Funciones de apoyo ─────────────────────────
-- Las reglas de acceso las usan para no depender unas de otras (evita recursión).

create or replace function public.es_dueno(p_persona uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select exists (
    select 1 from public.personas p
    where p.id = p_persona and p.usuario_id = (select auth.uid())
  );
$$;

create or replace function public.gestiona(p_persona uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select public.es_dueno(p_persona)
      or exists (
        select 1 from public.vinculos v
        where v.persona_id = p_persona and v.tutor_id = (select auth.uid())
      );
$$;

-- ───────────────────────── Reglas de acceso (RLS) ─────────────────────────

alter table public.personas         enable row level security;
alter table public.vinculos         enable row level security;
alter table public.codigos_vinculo  enable row level security;
alter table public.intentos_vinculo enable row level security;

drop policy if exists "personas_select_propia" on public.personas;
drop policy if exists "personas_insert_propia" on public.personas;
drop policy if exists "personas_update_propia" on public.personas;
drop policy if exists "personas_delete_propia" on public.personas;
drop policy if exists "personas_select" on public.personas;
drop policy if exists "personas_insert" on public.personas;
drop policy if exists "personas_update" on public.personas;
drop policy if exists "personas_delete" on public.personas;

-- Ver y editar: el propio paciente y los tutores vinculados.
-- La comprobación directa del dueño (usuario_id) hace falta además de gestiona(): al crear una
-- ficha y pedirla de vuelta, gestiona() todavía no ve la fila recién insertada.
create policy "personas_select" on public.personas
  for select to authenticated
  using (usuario_id = (select auth.uid()) or public.gestiona(id));
create policy "personas_update" on public.personas
  for update to authenticated
  using (usuario_id = (select auth.uid()) or public.gestiona(id))
  with check (usuario_id = (select auth.uid()) or public.gestiona(id));
-- Crear la ficha: solo cada cuenta la suya.
create policy "personas_insert" on public.personas
  for insert to authenticated with check (usuario_id = (select auth.uid()));
-- Borrarla directamente: solo el paciente. Los tutores usan borrar_cuenta_persona().
create policy "personas_delete" on public.personas
  for delete to authenticated using (usuario_id = (select auth.uid()));

drop policy if exists "vinculos_select" on public.vinculos;
drop policy if exists "vinculos_delete" on public.vinculos;
-- Un tutor ve sus vínculos y puede dejar de ser tutor; el paciente ve y quita los de su ficha.
create policy "vinculos_select" on public.vinculos
  for select to authenticated
  using (tutor_id = (select auth.uid()) or public.es_dueno(persona_id));
create policy "vinculos_delete" on public.vinculos
  for delete to authenticated
  using (tutor_id = (select auth.uid()) or public.es_dueno(persona_id));
-- Los vínculos solo se crean con canjear_codigo(): no hay política de inserción.

-- codigos_vinculo e intentos_vinculo no tienen políticas: solo las funciones de abajo las tocan.

revoke all on public.personas, public.vinculos, public.codigos_vinculo, public.intentos_vinculo from anon, authenticated;
grant select, insert, update, delete on public.personas to authenticated;
grant select, delete on public.vinculos to authenticated;

-- ───────────────────────── Fecha de modificación ─────────────────────────
-- La pone el servidor, no el móvil (los relojes pueden estar mal). Además, nadie puede
-- cambiar a quién pertenece una ficha.

create or replace function public.poner_updated_at()
returns trigger
language plpgsql
set search_path = ''
as $$
begin
  new.updated_at := now();
  if tg_op = 'UPDATE' then
    new.id := old.id;
    new.usuario_id := old.usuario_id;
  end if;
  return new;
end;
$$;

drop trigger if exists personas_updated_at on public.personas;
create trigger personas_updated_at
  before insert or update on public.personas
  for each row execute function public.poner_updated_at();

-- ───────────────────────── Vinculación con código ─────────────────────────

-- El paciente genera un código de 10 caracteres (válido 15 minutos y un solo uso).
-- Un código nuevo anula el anterior.
create or replace function public.generar_codigo_vinculo()
returns text
language plpgsql
security definer
set search_path = ''
as $$
declare
  v_persona uuid;
  v_codigo  text;
begin
  select id into v_persona from public.personas where usuario_id = (select auth.uid());
  if v_persona is null then
    raise exception 'sin_ficha';
  end if;
  v_codigo := upper(substr(replace(gen_random_uuid()::text, '-', ''), 1, 10));
  insert into public.codigos_vinculo (persona_id, codigo_hash, expira)
  values (v_persona, encode(sha256(convert_to(v_codigo, 'UTF8')), 'hex'), now() + interval '15 minutes')
  on conflict (persona_id) do update
    set codigo_hash = excluded.codigo_hash, expira = excluded.expira;
  return v_codigo;
end;
$$;

-- El tutor canjea el código y queda vinculado. Devuelve {ok, persona_id} o {ok:false, error}.
-- Los fallos no lanzan excepción: así se guardan los intentos aunque la llamada falle.
create or replace function public.canjear_codigo(p_codigo text)
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
declare
  v_uid     uuid := (select auth.uid());
  v_hash    text;
  v_persona uuid;
  v_dueno   uuid;
begin
  if v_uid is null then
    return jsonb_build_object('ok', false, 'error', 'sin_sesion');
  end if;

  delete from public.intentos_vinculo where creado < now() - interval '15 minutes';
  if (select count(*) from public.intentos_vinculo where usuario_id = v_uid) >= 5 then
    return jsonb_build_object('ok', false, 'error', 'demasiados_intentos');
  end if;

  v_hash := encode(
    sha256(convert_to(upper(regexp_replace(coalesce(p_codigo, ''), '[^0-9A-Za-z]', '', 'g')), 'UTF8')),
    'hex'
  );
  select c.persona_id, p.usuario_id into v_persona, v_dueno
  from public.codigos_vinculo c
  join public.personas p on p.id = c.persona_id
  where c.codigo_hash = v_hash and c.expira > now();

  if v_persona is null then
    insert into public.intentos_vinculo (usuario_id) values (v_uid);
    return jsonb_build_object('ok', false, 'error', 'codigo_invalido');
  end if;
  if v_dueno = v_uid then
    return jsonb_build_object('ok', false, 'error', 'es_tu_cuenta');
  end if;

  insert into public.vinculos (persona_id, tutor_id) values (v_persona, v_uid)
  on conflict do nothing;
  delete from public.codigos_vinculo where persona_id = v_persona;
  return jsonb_build_object('ok', true, 'persona_id', v_persona);
end;
$$;

-- ───────────────────────── Listados con nombres de usuario ─────────────────────────
-- El usuario es la parte anterior a la arroba del correo interno. Las apps no pueden leer
-- auth.users, así que se expone solo lo necesario y solo a quien corresponde.

-- Pacientes que gestiona el tutor que llama.
create or replace function public.mis_personas()
returns table (persona_id uuid, usuario text, nombre text, updated_at timestamptz)
language sql
stable
security definer
set search_path = ''
as $$
  select p.id,
         split_part(u.email, '@', 1),
         coalesce(p.ajustes -> 'profile' ->> 'preferred', ''),
         p.updated_at
  from public.vinculos v
  join public.personas p on p.id = v.persona_id
  join auth.users u on u.id = p.usuario_id
  where v.tutor_id = (select auth.uid())
  order by 3, 2;
$$;

-- Tutores vinculados al paciente que llama.
create or replace function public.mis_tutores()
returns table (tutor_id uuid, usuario text, creado timestamptz)
language sql
stable
security definer
set search_path = ''
as $$
  select v.tutor_id, split_part(u.email, '@', 1), v.creado
  from public.personas p
  join public.vinculos v on v.persona_id = p.id
  join auth.users u on u.id = v.tutor_id
  where p.usuario_id = (select auth.uid())
  order by v.creado;
$$;

-- ───────────────────────── Borrado de cuentas ─────────────────────────

-- Derecho de supresión: borra la cuenta de quien llama y todo lo suyo.
create or replace function public.borrar_mi_cuenta()
returns void
language sql
security definer
set search_path = ''
as $$
  delete from auth.users where id = (select auth.uid());
$$;

-- Un tutor vinculado (o el propio paciente) puede borrar la cuenta del paciente y sus datos.
create or replace function public.borrar_cuenta_persona(p_persona uuid)
returns void
language plpgsql
security definer
set search_path = ''
as $$
begin
  if not public.gestiona(p_persona) then
    raise exception 'sin_permiso';
  end if;
  delete from auth.users where id = (select usuario_id from public.personas where id = p_persona);
end;
$$;

-- ───────────────────────── Permisos de las funciones ─────────────────────────

revoke all on function public.es_dueno(uuid)              from public, anon, authenticated;
revoke all on function public.gestiona(uuid)              from public, anon, authenticated;
revoke all on function public.generar_codigo_vinculo()    from public, anon;
revoke all on function public.canjear_codigo(text)        from public, anon;
revoke all on function public.mis_personas()              from public, anon;
revoke all on function public.mis_tutores()               from public, anon;
revoke all on function public.borrar_mi_cuenta()          from public, anon;
revoke all on function public.borrar_cuenta_persona(uuid) from public, anon;

-- Las dos primeras las evalúan las reglas de acceso con el rol del usuario.
grant execute on function public.es_dueno(uuid) to authenticated;
grant execute on function public.gestiona(uuid) to authenticated;
grant execute on function public.generar_codigo_vinculo()    to authenticated;
grant execute on function public.canjear_codigo(text)        to authenticated;
grant execute on function public.mis_personas()              to authenticated;
grant execute on function public.mis_tutores()               to authenticated;
grant execute on function public.borrar_mi_cuenta()          to authenticated;
grant execute on function public.borrar_cuenta_persona(uuid) to authenticated;
