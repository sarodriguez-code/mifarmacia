import { useEffect, useRef, useState } from 'react'

/**
 * Como useState, pero guarda el valor en el almacenamiento del navegador
 * para que las rutas, fotos y ajustes del tutor sigan ahí al recargar o
 * cerrar la app. Si el guardado falla (por ejemplo, sin espacio), la app
 * sigue funcionando y se avisa con el evento "mifarmacia:storage-error".
 */
export function usePersistentState<T extends object>(key: string, initial: T) {
  const [value, setValue] = useState<T>(() => {
    try {
      const raw = localStorage.getItem(key)
      if (!raw) return initial
      const saved = JSON.parse(raw)
      // Mezcla con los valores iniciales para no romper si añadimos campos nuevos.
      return Array.isArray(initial) ? (saved as T) : ({ ...initial, ...saved } as T)
    } catch {
      return initial
    }
  })

  const first = useRef(true)
  useEffect(() => {
    if (first.current) {
      first.current = false
      return
    }
    try {
      localStorage.setItem(key, JSON.stringify(value))
    } catch {
      window.dispatchEvent(new CustomEvent('mifarmacia:storage-error'))
    }
  }, [key, value])

  return [value, setValue] as const
}
