# 🪙 Pisto

**Finanzas personales locales, sin banco, sin anuncios y sin cuentas.**

Pisto es una aplicación de escritorio para llevar tus finanzas en tu propia
computadora: cuentas, movimientos, presupuestos por categoría, metas de
ahorro, varias monedas con tasas manuales, informes y exportación a CSV.

> "Pisto" es como se le dice al dinero en El Salvador. Esta app está pensada
> para El Salvador y Latinoamérica, pero sirve en cualquier parte.

---

## ✨ Características

- 🔒 **Local primero**: todo se guarda en una base SQLite en tu computadora.
  Sin conexión a tu banco, sin telemetría, sin registro.
- 👛 **Cuentas**: efectivo, banco, tarjetas y ahorro, cada una con su moneda.
- 🧾 **Movimientos**: ingresos y gastos con fecha, categoría y nota.
- 🧮 **Presupuestos**: límites mensuales por categoría con alertas visuales
  al 80 % y 100 %, y copia del mes anterior en un clic.
- 🎯 **Metas de ahorro**: aparta poco a poco y mira tu progreso.
- 💱 **Multimoneda**: moneda base configurable (USD por defecto) y tasas de
  cambio **manuales** — la app nunca consulta internet.
- 📊 **Informes**: ingresos vs gastos, tasa de ahorro, gasto por categoría y
  tendencia de hasta 12 meses.
- 🧾 **Importar recibos** (CSV de recibos-sv): de la foto del recibo al gasto
  registrado, sin teclear.
- ⬇ **Tus datos, tuyos**: exportación a CSV y respaldo/restauración en JSON.
- 🇪🇸 **Interfaz completa en español**.

## 🚀 Instalación

Descarga el instalador para tu sistema desde
[Releases](https://github.com/Jxvxxzzs/pisto/releases):

| Sistema | Archivo |
|---------|---------|
| Windows | `Pisto_*_x64-setup.exe` / `.msi` |
| Linux   | `pisto_*_amd64.deb` / `.AppImage` |
| Android | `pisto_*_arm64.apk` (experimental) |

## 🛠️ Desarrollo

Requisitos: [Rust](https://rustup.rs), Node.js 20+,
[Requisitos de Tauri v2](https://v2.tauri.app/start/prerequisites/).

```bash
npm install
npm run tauri dev      # desarrollo
npm run tauri build    # instalador de producción
npm run check          # tipos y a11y del frontend
cargo test             # pruebas del backend (src-tauri)
```

## 🧱 Tecnología

- **Backend**: Rust + Tauri v2, SQLite (`rusqlite`), importes como enteros
  en centavos para evitar errores de coma flotante.
- **Frontend**: SvelteKit 2 + Svelte 5 + TypeScript, sin framework CSS.

## 🔐 Privacidad

Pisto no hace ninguna conexión a internet, no incluye analítica ni
anuncios, y no pide cuentas. La base de datos vive en la carpeta de datos
de tu usuario. Los respaldos los generas y guardas tú.

## 🤖 Nota

Esta aplicación fue creada con asistencia de IA (OpenCode + GLM) como
proyecto de demostración de código abierto.

## 📄 Licencia

[MIT](LICENSE)
