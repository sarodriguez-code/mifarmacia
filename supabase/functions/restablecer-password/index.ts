// Edge Function de Supabase: un tutor vinculado restablece la contraseña de un paciente.
//
// Por qué hace falta una función: cambiar la contraseña de otra cuenta exige la clave de servicio,
// que nunca puede ir en la app. Aquí la clave la inyecta Supabase en el entorno de la función
// (SUPABASE_SERVICE_ROLE_KEY) y no sale de ahí.
//
// Cómo se despliega: Supabase → Edge Functions → Deploy a new function → Via Editor.
// Nombre: restablecer-password. Se pega este archivo y se pulsa Deploy.
//
// Qué comprueba antes de cambiar nada:
//   1. Que la petición trae una sesión válida.
//   2. Que quien llama es tutor vinculado a ese paciente (lo decide la base de datos con las
//      mismas reglas de acceso de la app, no esta función).
//   3. Que la contraseña nueva tiene entre 8 y 72 caracteres.

import { createClient } from 'npm:@supabase/supabase-js@2'

const CORS = {
  'Access-Control-Allow-Origin': '*',
  'Access-Control-Allow-Headers': 'authorization, x-client-info, apikey, content-type',
  'Access-Control-Allow-Methods': 'POST, OPTIONS',
}

const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i

function respond(status, body) {
  return new Response(JSON.stringify(body), { status, headers: { ...CORS, 'Content-Type': 'application/json' } })
}

Deno.serve(async (req) => {
  if (req.method === 'OPTIONS') return new Response('ok', { headers: CORS })
  if (req.method !== 'POST') return respond(405, { error: 'metodo_no_permitido' })

  const authorization = req.headers.get('Authorization') ?? ''
  if (!authorization.startsWith('Bearer ')) return respond(401, { error: 'sin_sesion' })

  let body
  try {
    body = await req.json()
  } catch {
    return respond(400, { error: 'peticion_invalida' })
  }
  const personaId = body?.persona_id
  const password = body?.password
  if (typeof personaId !== 'string' || !UUID.test(personaId)) return respond(400, { error: 'peticion_invalida' })
  if (typeof password !== 'string' || password.length < 8 || password.length > 72) {
    return respond(400, { error: 'password_invalida' })
  }

  const url = Deno.env.get('SUPABASE_URL')
  const publicKey = req.headers.get('apikey') ?? Deno.env.get('SUPABASE_ANON_KEY')
  const serviceKey = Deno.env.get('SUPABASE_SERVICE_ROLE_KEY')
  if (!url || !publicKey || !serviceKey) return respond(500, { error: 'configuracion' })

  // Todo lo que sigue, hasta el cambio final, se hace con la sesión de quien llama: así lo que ve
  // y lo que puede tocar lo deciden las reglas de acceso de la base de datos.
  const caller = createClient(url, publicKey, {
    global: { headers: { Authorization: authorization } },
    auth: { persistSession: false },
  })
  const { data: userData, error: userError } = await caller.auth.getUser()
  const userId = userData?.user?.id
  if (userError || !userId) return respond(401, { error: 'sin_sesion' })

  // Solo un tutor vinculado: ni el propio paciente ni un tutor sin vínculo.
  const { data: link } = await caller
    .from('vinculos')
    .select('persona_id')
    .eq('persona_id', personaId)
    .eq('tutor_id', userId)
    .maybeSingle()
  if (!link) return respond(403, { error: 'sin_permiso' })

  const { data: persona } = await caller.from('personas').select('usuario_id').eq('id', personaId).maybeSingle()
  if (!persona?.usuario_id) return respond(403, { error: 'sin_permiso' })

  const admin = createClient(url, serviceKey, { auth: { persistSession: false } })
  const { error } = await admin.auth.admin.updateUserById(persona.usuario_id, { password })
  if (error) {
    const weak = error.code === 'weak_password'
    return respond(400, { error: weak ? 'password_debil' : 'no_se_pudo' })
  }
  return respond(200, { ok: true })
})
