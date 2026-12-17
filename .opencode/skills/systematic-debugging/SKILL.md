---
name: systematic-debugging
description: Úsala ante cualquier bug, fallo de test o comportamiento inesperado, antes de proponer arreglos. Busca primero la causa raíz con evidencia.
---

# Systematic Debugging (adaptada)

Adaptada de `obra/superpowers` (MIT), recortada para OpenCode y sin referencias
a ficheros hermanos del repo original.

## Ley de hierro

```
SIN INVESTIGACIÓN DE CAUSA RAÍZ, NO HAY ARREGLOS
```

## Fase 1 — Investigación

1. Lee el mensaje de error completo (línea, ruta, código). No lo saltes.
2. Reproduce el síntoma: ¿pasa siempre? ¿con qué pasos exactos? Si no se
   puede reproducir, reúne datos; no adivines.
3. Revisa cambios recientes y diferencias de entorno (en este repo: ¿Node 16
   vs 18+? ¿git ausente? ¿localStorage de otro navegador/perfil?).
4. Recoge evidencia por capas antes de opinar: qué entra y qué sale en cada
   frontera (p. ej. fuente → `web/scripts/build-single.mjs` → `web/OpeningAuction.html` →
   navegador; o `localStorage` → `loadExcluded()` → `sourceForConfig()` →
   `createGame()`). Localiza la capa que falla.
5. Traza el flujo hacia atrás: ¿dónde nace el valor malo? Arregla el origen,
   no el síntoma.

## Fase 2 — Patrón

- Busca un ejemplo que funcione en este mismo codebase y cumple la misma
  función. En este repo hay mucho código que ya resuelve bien lo análogo
  (p. ej. `saveGame`/`validGameSave` validan y persisten; compáralos con lo
  que falla).
- Lista **todas** las diferencias entre lo que funciona y lo que no, por
  pequeñas que parezcan. No descartes ninguna con «eso no puede influir».

## Fase 3 — Hipótesis

- Una sola hipótesis, escrita: «Creo que X es la causa porque Y».
- Prueba mínima, una variable cada vez. Si no se confirma, hipótesis nueva;
  no acumules arreglos encima del anterior.
- Si no sabes algo, dilo. Investigar más vale más que fingir.

## Fase 4 — Implementación

1. Primero un caso que reproduzca el fallo (test automatizado si encaja en
   `web/tests/`; si no, un script/comprobación desechable y honesto).
2. Un solo arreglo, en la causa raíz. Nada de «y de paso…».
3. Verifica con la skill `verification-before-completion` antes de darlo por
   bueno.
4. Si el arreglo no funciona: vuelve a Fase 1. Tras **3 arreglos fallidos,
   para y cuestiona la arquitectura** con el usuario; no intentes el cuarto
   parche en silencio.

## Señales de alarma (STOP, vuelve a Fase 1)

«Arreglo rápido y ya miro después» · «probemos a ver» · varios cambios a la
vez · saltarse el test · proponer soluciones sin haber trazado el flujo ·
«una última intentona» cuando ya van dos.

## Síntomas típicos de este proyecto

- Vídeo que no arranca → 503 de AnimeThemes, autoplay bloqueado, o token de
  carga obsoleto en `loadOpening()`; distingue la capa con consola/red.
- Clip que nunca revela el título → `timeupdate`, temporizador de seguridad
  o la promesa de `play()` rechazada.
- Partida que «olvida» opciones → qué se guarda en `CONFIG_KEY` vs
  `GAME_KEY` y qué solo vive en memoria (`ui.*`).
- HTML único desincronizado → ¿se editó la fuente sin correr
  `web/scripts/build-single.mjs`?
