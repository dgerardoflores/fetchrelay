# Localización de la interfaz

La interfaz de escritorio ofrece español latinoamericano y inglés. Los textos
se mantienen en `web/i18n.js`; el selector guarda la preferencia localmente.

## Criterios de redacción

- Usar español neutro y tratar al usuario de tú en las instrucciones.
- Usar infinitivos breves en botones: «Enviar», «Guardar», «Agregar».
- Mantener en inglés las etiquetas técnicas habituales: Params, Headers, Body,
  Auth, Scripts, Pre-request Script, Test Script, Basic Auth, Bearer Token y API Key.
  Usar solicitud, respuesta, entorno y colección para el texto general.
- Conservar nombres de protocolos y formatos como HTTP, JSON, GraphQL,
  form-data y Bearer cuando identifican valores técnicos.
- No traducir nombres de colecciones, variables, scripts, URLs ni respuestas.
- Revisar las cadenas dentro de la pantalla y comprobar que no se corten.

Al agregar una cadena, incluirla en ambos idiomas y ejecutar
`node --test web/tests/*.test.js`. Los mensajes de servidores externos se
muestran tal como llegan.

Referencias
[Guía de español neutro de Microsoft](https://download.microsoft.com/download/4/3/1/431d9836-40dc-4f2b-aafc-def5c7b5d0f3/spa-neu-StyleGuide.pdf)
y [guía de redacción internacional de Google](https://developers.google.com/style/translation).
