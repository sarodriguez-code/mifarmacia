import { useState, type FormEvent, type ReactNode } from 'react'

export type RouteKey = 'out' | 'back'
export type Reading = 'pictograms' | 'uppercase' | 'autonomous'
export type TextSize = 'regular' | 'large'
type Contact = { name: string; relation: string; phone: string }
type Pharmacy = { id: string; name: string; address: string; hours: string; pharmacist: string }
const emptyContact = { name: '', relation: '', phone: '' }
export const initialSettings = {
  profile: { fullName: '', preferred: 'Ane', birth: '', address: '', reading: 'uppercase' as Reading, hand: '', fineMotor: false, textSize: 'regular' as TextSize },
  pharmacies: [{ id: 'example', name: 'Farmacia de ejemplo', address: 'Calle del Olmo, 12', hours: 'Lun–vie · 9:00–19:00', pharmacist: 'Elena' }] as Pharmacy[],
  usual: 'example',
  contacts: { primary: { ...emptyContact }, secondary: { ...emptyContact } },
  safety: { radius: 35, delay: 1, pin: '1234', departure: false, arrival: false },
  consent: { location: false, photos: false, emergency: false, signature: '', date: '' },
}
export type Settings = typeof initialSettings
export type Section = 'profile' | 'pharmacies' | 'routes' | 'contacts' | 'safety' | 'consent'
export type TutorPreview = { page: 'pin' | 'settings' | 'walk' | Section; draft?: 'new' | 'edit'; route?: RouteKey; camera?: boolean; reorder?: boolean; pharmacyForm?: boolean }

export const tutorFocus = 'focus-visible:outline-3 focus-visible:outline-offset-2 focus-visible:outline-[#0D47A1]'
export const tutorPrimary = `inline-flex min-h-12 cursor-pointer items-center justify-center gap-2 rounded-[14px] bg-[#71be52] px-4 py-3 text-center text-base leading-[1.4] font-semibold text-white active:bg-[#124416] ${tutorFocus}`
export const tutorSecondary = `inline-flex min-h-11 cursor-pointer items-center justify-center gap-2 rounded-[14px] border border-[#A3B4A8] bg-white px-3 py-2 text-center text-[0.9375rem] font-semibold text-[#71be52] ${tutorFocus}`
export const tutorField = `mt-1.5 min-h-11 w-full min-w-0 rounded-xl border border-[#9FAEA4] bg-white px-3 py-2 text-base font-normal text-[#121212] ${tutorFocus}`
export const tutorCard = 'rounded-[20px] border border-[#DEE5DF] bg-white'

export function TutorTitle({ title, children }: { title: string; children?: ReactNode }) {
  return <div className="mb-4"><h1 id="tutor-title" tabIndex={-1} className="rounded-sm text-[2rem] leading-tight font-bold">{title}</h1>{children && <p className="mt-1.5 text-base text-[#3D4D43]">{children}</p>}</div>
}

export function SaveBack({ onBack, onSave }: { onBack: () => void; onSave?: () => void }) {
  return <div className="mt-2 grid grid-cols-2 gap-2.5">
    <button type={onSave ? 'button' : 'submit'} onClick={onSave} className={`${tutorPrimary} min-h-14 uppercase`}>Guardar</button>
    <button type="button" onClick={onBack} className={`${tutorSecondary} min-h-14 uppercase`}>Volver</button>
  </div>
}

export function TextField({ label, name, value = '', type = 'text', required, inputMode, maxLength = 100, pattern, placeholder }: {
  label: string; name: string; value?: string; type?: string; required?: boolean; inputMode?: 'numeric'; maxLength?: number; pattern?: string; placeholder?: string
}) {
  return <label className="block min-w-0 text-sm font-bold">{label}<input name={name} defaultValue={value} type={type} required={required} inputMode={inputMode} maxLength={maxLength} pattern={pattern} placeholder={placeholder} autoComplete="off" className={tutorField} /></label>
}

const inputText = (values: FormData, key: string) => String(values.get(key) ?? '').trim()
const normalizePhone = (number: string) => number.replace(/[\s().-]/g, '')
const isPhone = (number: string) => /^\+?\d{7,15}$/.test(normalizePhone(number))

function SelectField({ name, label, value, options }: { name: string; label: string; value: string | number; options: [string | number, string][] }) {
  return <label className="block min-w-0 text-sm font-bold">{label}<select name={name} defaultValue={value} className={tutorField}>{options.map(([key, text]) => <option key={key} value={key}>{text}</option>)}</select></label>
}

function Check({ name, checked, children }: { name: string; checked: boolean; children: ReactNode }) {
  return <label className="flex min-h-11 cursor-pointer items-center gap-3 py-2 text-[0.9375rem] font-semibold"><input name={name} type="checkbox" defaultChecked={checked} className={`size-5 shrink-0 accent-[#71be52] ${tutorFocus}`} /><span>{children}</span></label>
}

function OptionSet({ name, title, value, options }: { name: string; title: string; value: number; options: [number, string][] }) {
  return <fieldset><legend className="mb-2 text-sm font-bold">{title}</legend><div className="flex flex-wrap gap-2">
    {options.map(([key, label]) => <label key={key} className={`relative flex min-h-11 flex-1 cursor-pointer items-center justify-center rounded-xl border border-[#9FAEA4] px-2.5 text-center text-sm font-semibold whitespace-nowrap has-checked:border-[#71be52] has-checked:bg-[#E8F5E9] has-checked:text-[#71be52] has-focus-visible:outline-3 has-focus-visible:outline-offset-2 has-focus-visible:outline-[#0D47A1]`}><input type="radio" name={name} value={key} defaultChecked={value === key} className="sr-only" />{label}</label>)}
  </div></fieldset>
}

const formInfo = {
  profile: ['Perfil de la persona', 'Personaliza cómo Ane ve y usa MiFarmacia.'],
  contacts: ['Contactos de emergencia', 'Ten a mano los teléfonos de dos personas de confianza.'],
  safety: ['Seguridad', 'Configura las preferencias de acompañamiento.'],
  consent: ['Consentimientos', 'Registra las autorizaciones del tutor para esta sesión.'],
} as const

export function SettingsForm({ section, settings, onSave, onBack }: {
  section: keyof typeof formInfo; settings: Settings; onSave: (next: Settings) => void; onBack: () => void
}) {
  const [notice, setNotice] = useState('')
  const [title, description] = formInfo[section]
  const { profile, contacts, safety, consent } = settings

  function save(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    const values = new FormData(event.currentTarget)
    const text = (key: string) => inputText(values, key)
    if (section === 'profile') {
      onSave({ ...settings, profile: {
        fullName: text('fullName'), preferred: text('preferred') || text('fullName').split(' ')[0] || 'Ane', birth: text('birth'), address: text('address'),
        reading: text('reading') as Reading, hand: text('hand'), fineMotor: values.has('fineMotor'), textSize: text('textSize') as TextSize,
      } })
    } else if (section === 'contacts') {
      const read = (key: string): Contact => ({ name: text(`${key}Name`), relation: text(`${key}Relation`), phone: text(`${key}Phone`) })
      const primary = read('primary')
      const secondary = read('secondary')
      if ([primary, secondary].some(({ phone }) => phone && !isPhone(phone))) {
        setNotice('Revisa los teléfonos: cada número debe tener de 7 a 15 dígitos.')
        return
      }
      onSave({ ...settings, contacts: { primary, secondary } })
    } else if (section === 'safety') {
      const pin = text('pin')
      const confirmation = text('confirmation')
      if ((pin || confirmation) && (!/^\d{4}$/.test(pin) || pin !== confirmation)) {
        setNotice('Escribe el mismo PIN de cuatro dígitos en los dos campos.')
        return
      }
      onSave({ ...settings, safety: { radius: Number(text('radius')), delay: Number(text('delay')), pin: pin || safety.pin, departure: values.has('departure'), arrival: values.has('arrival') } })
    } else {
      onSave({ ...settings, consent: { location: values.has('location'), photos: values.has('photos'), emergency: values.has('emergency'), signature: text('signature'), date: text('date') } })
    }
  }

  return <>
    <TutorTitle title={title}>{description}</TutorTitle>
    <form onSubmit={save} className={`${tutorCard} grid gap-3 p-4`}>
      {section === 'profile' && <>
        <TextField label="Nombre completo" name="fullName" value={profile.fullName} />
        <TextField label="Nombre preferido" name="preferred" value={profile.preferred} maxLength={32} />
        <TextField label="Fecha de nacimiento" name="birth" value={profile.birth} type="date" />
        <TextField label="Dirección del domicilio" name="address" value={profile.address} />
        <SelectField label="Nivel de lectoescritura" name="reading" value={profile.reading} options={[['pictograms', 'Solo pictogramas'], ['uppercase', 'Palabras en mayúsculas'], ['autonomous', 'Lectura autónoma']]} />
        <SelectField label="Motricidad · mano preferida" name="hand" value={profile.hand} options={[['', 'Sin indicar'], ['right', 'Diestro/a'], ['left', 'Zurdo/a']]} />
        <Check name="fineMotor" checked={profile.fineMotor}>Dificultad de motricidad fina</Check>
        <SelectField label="Tamaño de texto" name="textSize" value={profile.textSize} options={[['regular', 'Estándar'], ['large', 'Grande']]} />
      </>}
      {section === 'contacts' && <>
        {(['primary', 'secondary'] as const).map((key) => <fieldset key={key} className="grid gap-2.5">
          <legend className="mb-2 font-bold text-[#71be52]">{key === 'primary' ? 'Contacto principal' : 'Contacto secundario'}</legend>
          <TextField label="Nombre" name={`${key}Name`} value={contacts[key].name} />
          <TextField label="Parentesco" name={`${key}Relation`} value={contacts[key].relation} />
          <TextField label="Teléfono" name={`${key}Phone`} value={contacts[key].phone} type="tel" maxLength={24} />
        </fieldset>)}
        <button type="button" className={tutorSecondary} onClick={(event) => {
          const form = event.currentTarget.form
          if (!form) return
          const data = new FormData(form)
          const number = inputText(data, 'primaryPhone') || inputText(data, 'secondaryPhone')
          if (!isPhone(number)) setNotice('Introduce un teléfono válido para abrir el marcador.')
          else {
            setNotice('Confirma la llamada en el marcador de tu dispositivo.')
            window.location.href = `tel:${normalizePhone(number)}`
          }
        }}>Probar llamada SOS</button>
        <p className="text-sm text-[#3D4D43]">La prueba abre el marcador; no envía avisos.</p>
      </>}
      {section === 'safety' && <>
        <OptionSet name="radius" title="Radio de tolerancia de desvío" value={safety.radius} options={[[20, '20 m'], [35, '35 m'], [50, '50 m']]} />
        <OptionSet name="delay" title="Tiempo antes del aviso silencioso" value={safety.delay} options={[[1, '1 min'], [2, '2 min']]} />
        <fieldset className="grid gap-2 border-y border-[#DEE5DF] py-3">
          <legend className="pr-2 text-sm font-bold">Cambiar PIN del tutor</legend>
          <TextField label="Nuevo PIN" name="pin" type="password" inputMode="numeric" maxLength={4} pattern="[0-9]{4}" placeholder="4 dígitos" />
          <TextField label="Repetir PIN" name="confirmation" type="password" inputMode="numeric" maxLength={4} pattern="[0-9]{4}" />
        </fieldset>
        <fieldset>
          <legend className="text-sm font-bold">Avisos al tutor</legend>
          <Check name="departure" checked={safety.departure}>Al salir</Check>
          <Check name="arrival" checked={safety.arrival}>Al llegar</Check>
        </fieldset>
        <p className="rounded-xl bg-[#E3F2FD] px-3 py-2 text-sm text-[#0D47A1]">El prototipo no detecta desvíos ni envía avisos automáticos.</p>
      </>}
      {section === 'consent' && <>
        <fieldset className="divide-y divide-[#DEE5DF]">
          <legend className="mb-1 text-sm font-bold text-[#71be52]">Autorizaciones</legend>
          <Check name="location" checked={consent.location}>Autorizo el uso de la geolocalización.</Check>
          <Check name="photos" checked={consent.photos}>Autorizo el almacenamiento de fotos de los hitos.</Check>
          <Check name="emergency" checked={consent.emergency}>Entiendo que MiFarmacia no es un servicio de emergencias.</Check>
        </fieldset>
        <TextField label="Firma del tutor" name="signature" value={consent.signature} />
        <TextField label="Fecha" name="date" value={consent.date} type="date" />
        <p className="text-sm text-[#3D4D43]">Este registro de prueba no activa servicios ni se guarda fuera de la sesión.</p>
      </>}
      {notice && <p role="status" className="text-sm font-bold text-[#0D47A1]">{notice}</p>}
      <SaveBack onBack={onBack} />
    </form>
  </>
}

export function Pharmacies({ settings, onSave, onBack, showAdd = false }: { settings: Settings; onSave: (next: Settings) => void; onBack: () => void; showAdd?: boolean }) {
  const [list, setList] = useState(settings.pharmacies)
  const [usual, setUsual] = useState(settings.usual)
  const [editing, setEditing] = useState<Pharmacy | 'new' | null>(showAdd ? 'new' : null)
  const [notice, setNotice] = useState('')
  const item = editing === 'new' ? undefined : editing

  return editing ? <>
    <TutorTitle title={item ? 'Editar farmacia' : 'Añadir farmacia'}>Introduce los datos que verá el tutor.</TutorTitle>
    <form className={`${tutorCard} grid gap-3 p-4`} onSubmit={(event) => {
      event.preventDefault()
      const data = new FormData(event.currentTarget)
      const get = (key: string) => inputText(data, key)
      const next = { id: item?.id ?? crypto.randomUUID(), name: get('name'), address: get('address'), hours: get('hours'), pharmacist: get('pharmacist') }
      if (!next.name || !next.address) { setNotice('Escribe el nombre y la dirección.'); return }
      setList(item ? list.map((pharmacy) => pharmacy.id === item.id ? next : pharmacy) : [...list, next])
      if (data.has('usual') || !usual) setUsual(next.id)
      setNotice('')
      setEditing(null)
    }}>
      <TextField name="name" label="Nombre" value={item?.name} required />
      <TextField name="address" label="Dirección" value={item?.address} required />
      <TextField name="hours" label="Horario" value={item?.hours} />
      <TextField name="pharmacist" label="Farmacéutico/a de referencia" value={item?.pharmacist} />
      <Check name="usual" checked={Boolean(item && item.id === usual)}>Marcar como farmacia habitual</Check>
      {notice && <p role="alert" className="text-sm font-semibold text-[#0D47A1]">{notice}</p>}
      <SaveBack onBack={() => { setNotice(''); setEditing(null) }} />
    </form>
  </> : <>
    <TutorTitle title="Farmacias">Guarda farmacias y selecciona una como habitual.</TutorTitle>
    <fieldset className="grid gap-3">
      <legend className="sr-only">Seleccionar farmacia habitual</legend>
      {list.map((pharmacy) => <article key={pharmacy.id} className={`${tutorCard} p-4`}>
        <div className="flex flex-wrap items-center justify-between gap-2">
          <h2 className="text-lg font-bold break-words">{pharmacy.name}</h2>
          {usual === pharmacy.id && <span className="rounded-full bg-[#E8F5E9] px-2.5 py-1 text-sm font-bold text-[#71be52]">Habitual</span>}
        </div>
        <p className="mt-1 text-sm break-words text-[#3D4D43]">{pharmacy.address}</p>
        <p className="mt-1 text-sm break-words text-[#3D4D43]">Horario: {pharmacy.hours || 'Sin indicar'}</p>
        <p className="mt-1 text-sm break-words text-[#3D4D43]">Profesional de referencia: {pharmacy.pharmacist || 'Sin indicar'}</p>
        <div className="mt-2 flex flex-wrap items-center gap-x-3">
          <label className="flex min-h-11 cursor-pointer items-center gap-2 text-sm font-semibold"><input name="usual-pharmacy" type="radio" checked={usual === pharmacy.id} onChange={() => setUsual(pharmacy.id)} className={`size-5 accent-[#71be52] ${tutorFocus}`} />Farmacia habitual</label>
          <button type="button" className={tutorSecondary} onClick={() => setEditing(pharmacy)} aria-label={`Editar ${pharmacy.name}`}>Editar</button>
        </div>
      </article>)}
    </fieldset>
    <button type="button" className={`${tutorSecondary} mt-3`} onClick={() => setEditing('new')}>+ Añadir farmacia</button>
    <SaveBack onBack={onBack} onSave={() => onSave({ ...settings, pharmacies: list, usual })} />
  </>
}
