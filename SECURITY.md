# Seguridad y privacidad

## Filosofía

Pisto es **local primero**:

- No hace **ninguna** conexión a internet: sin banco, sin APIs, sin telemetría,
  sin anuncios y sin analítica.
- No pide cuentas ni registro: no hay servidores con tus datos.
- Los datos viven en una base SQLite en la carpeta de datos de tu usuario
  (`%APPDATA%\io.github.jxvxxzzs.pisto` en Windows).
- Las tasas de cambio son **manuales**: tú decides y escribes los valores.

## Datos sensibles

- La base de datos no va cifrada: es el mismo nivel de protección que tu
  cuenta de usuario de Windows/Linux. Si compartes la computadora, usa
  sesiones separadas.
- Los respaldos (JSON) y exportaciones (CSV) contienen tus datos en texto
  plano: guárdalos donde tú controles el acceso.
- Puedes borrar todo desinstalando la app y eliminando la carpeta de datos.

## Reporte de vulnerabilidades

Por favor abre un [issue](https://github.com/Jxvxxzzs/pisto/issues) describiendo
el problema. Es un proyecto de demostración con soporte comunitario.

## Nota sobre auditoría de dependencias npm

Durante el desarrollo se detectaron avisos de `npm audit` en `@sveltejs/kit`
(SSR, prerender y formularios remotos). Se migró a SvelteKit 3 / adapter-static 4
con `npm audit fix`, quedando **0 vulnerabilidades conocidas**. Además, Pisto
compila como SPA estática embebida en Tauri: no hay servidor Node en
producción, por lo que las clases de vulnerabilidad descritas en esos avisos
(redirecciones de formularios, cabeceras de caché en prerender, parsing de
formularios remotos) no aplican a la aplicación empaquetada.
