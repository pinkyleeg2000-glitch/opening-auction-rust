---
name: verification-before-completion
description: Úsala antes de afirmar que algo está terminado, arreglado o pasa los tests. Exige ejecutar la verificación en este mensaje y mostrar su salida real.
---

# Verification Before Completion (adaptada)

Adaptada de `obra/superpowers` (MIT), recortada y con los comandos de este repo.

## Ley de hierro

```
SIN EVIDENCIA FRESCA DE VERIFICACIÓN, NO HAY AFIRMACIONES DE ÉXITO
```

## La puerta (gate)

Antes de decir «hecho», «arreglado» o «pasa»:

1. IDENTIFICA qué comando prueba esa afirmación.
2. EJECUTA el comando completo, en este mensaje, ahora.
3. LEE la salida entera y el código de salida; cuenta los fallos.
4. VERIFICA: si la salida no lo confirma, di el estado real con evidencia.
5. SOLO ENTONCES afirma, citando la evidencia.

Saltarse un paso es no verificar.

## Verificación mínima de este proyecto

```bash
node --check web/app.js
node --check web/state.js
node web/scripts/build-single.mjs        # regenera web/OpeningAuction.html
node --test web/tests/state.test.js web/tests/app-structure.test.js
```

- `node --test` exige **Node 18+**. Si la máquina tiene Node 16, dilo
  explícitamente («no ejecutable aquí: Node v16») y aporta evidencia
  alternativa honesta (syntax check + simulación del logic afectado). Nunca
  afirmes «tests pasan» sin haber visto «0 fallos» en la salida.
- Tras tocar fuentes, confirma que el HTML único casa con ellas:
  re-deriva el contenido con la misma lógica de `web/scripts/build-single.mjs` y compara
  igualdad exacta con `web/OpeningAuction.html`. Decir «está sincronizado» exige
  esa comparación, no una impresión visual.
- Cambios de UI/vídeo/galería: verificación en navegador (skill `browser`):
  abrir `web/OpeningAuction.html`, consola sin errores, flujo completo
  (clip → revelado → puja → siguiente) y screenshot si toca layout.

## Fallos frecuentes

| Afirmación | Evidencia necesaria | No sirve |
|---|---|---|
| Tests pasan | Salida del runner con 0 fallos | «Debería pasar» |
| Build OK | `build-single.mjs` con exit 0 | Que el linter/syntax pase |
| Bug arreglado | Síntoma original reprobado tras el fix | «Ya cambié el código» |
| HTML sincronizado | Comparación byte a byte en memoria | Que existan 3 textos en el fichero |
| Requisito cumplido | Checklist línea a línea contra lo pedido | Tests verdes a secas |

## Señales de alarma (STOP)

«Debería funcionar» · «seguramente» · «parece» · satisfacción antes de
verificar · «solo esta vez» · verificar parcialmente · confiar en el informe
de otro agente sin mirar la salida o el diff.
