// UI copy only. Protocol names, user data, code and wire values stay unchanged.
export const messages = {
  es: {
    collections:'Colecciones', environments:'Entornos', globals:'Variables globales',
    searchCollections:'Buscar colecciones', newCollection:'Nueva colección',
    newRequest:'Nueva solicitud', saveRequest:'Guardar solicitud', name:'Nombre',
    noEnvironment:'Sin entorno', active:'Activo', createEnvironment:'Crear entorno',
    environmentName:'Nombre del entorno', edit:'Editar', close:'Cerrar', save:'Guardar',
    send:'Enviar', sending:'Enviando…', urlPlaceholder:'Escribe la URL',
    params:'Params', headers:'Headers', body:'Body', auth:'Auth', scripts:'Scripts',
    bulkEdit:'Editar en bloque', tableView:'Ver tabla', key:'Clave', value:'Valor',
    addKey:'Agregar clave', type:'Tipo', deleteRow:'Eliminar fila', text:'Texto', file:'Archivo',
    raw:'raw', none:'none', binary:'binary', variables:'Variables',
    query:'Query', fileLoaded:'Archivo cargado', preRequest:'Pre-request Script',
    testScript:'Test Script', response:'Respuesta', noResponse:'Aún no hay respuesta',
    responseBody:'Body', responseHeaders:'Headers', tests:'Tests',
    selectCollection:'Selecciona una colección', globalScope:'Globales', environmentScope:'Entorno',
    collectionScope:'Colección', activeEnvironment:'Entorno activo',
    readOnly:'Solo lectura. Cierra la otra instancia de FetchRelay para guardar cambios.',
    changeLayout:'Cambiar distribución', resizePanels:'Tamaño de los paneles', language:'Idioma',
    basic:'Basic Auth', bearer:'Bearer Token', apiKey:'API Key',
    jwt:'JWT (usuario)', cookie:'Cookie', user:'Usuario', password:'Contraseña',
    token:'Token', keyName:'Nombre de la clave', keyValue:'Valor de la clave',
    secret:'Secreto', subject:'Asunto', cookieValue:'Valor de la cookie',
    noCollectionError:'Selecciona una colección existente.',
    requiredName:'Escribe un nombre.', readOnlyError:'El espacio de trabajo es de solo lectura.',
    missingCollection:'La colección no existe.'
  },
  en: {
    collections:'Collections', environments:'Environments', globals:'Global variables',
    searchCollections:'Search collections', newCollection:'New collection',
    newRequest:'New request', saveRequest:'Save request', name:'Name',
    noEnvironment:'No environment', active:'Active', createEnvironment:'Create environment',
    environmentName:'Environment name', edit:'Edit', close:'Close', save:'Save',
    send:'Send', sending:'Sending…', urlPlaceholder:'Enter a URL',
    params:'Params', headers:'Headers', body:'Body', auth:'Authorization', scripts:'Scripts',
    bulkEdit:'Bulk edit', tableView:'Table view', key:'Key', value:'Value',
    addKey:'Add key', type:'Type', deleteRow:'Delete row', text:'Text', file:'File',
    raw:'raw', none:'none', binary:'binary', variables:'Variables',
    query:'Query', fileLoaded:'File loaded', preRequest:'Pre-request script',
    testScript:'Test script', response:'Response', noResponse:'No response yet',
    responseBody:'Body', responseHeaders:'Headers', tests:'Tests',
    selectCollection:'Select a collection', globalScope:'Globals', environmentScope:'Environment',
    collectionScope:'Collection', activeEnvironment:'Active environment',
    readOnly:'Read-only. Close the other FetchRelay instance to save changes.',
    changeLayout:'Change layout', resizePanels:'Panel size', language:'Language',
    basic:'Basic authentication', bearer:'Bearer token', apiKey:'API key',
    jwt:'JWT (user)', cookie:'Cookie', user:'Username', password:'Password',
    token:'Token', keyName:'Key name', keyValue:'Key value',
    secret:'Secret', subject:'Subject', cookieValue:'Cookie value',
    noCollectionError:'Select an existing collection.',
    requiredName:'Enter a name.', readOnlyError:'The workspace is read-only.',
    missingCollection:'The collection does not exist.'
  }
};

export function translate(locale, key) {
  return messages[locale]?.[key] ?? messages.en[key] ?? key;
}

const backendErrors = {
  'Selecciona una colección existente.':'noCollectionError',
  'Nombre requerido':'requiredName',
  'El espacio de trabajo está en modo de solo lectura.':'readOnlyError',
  'Colección inexistente':'missingCollection'
};

export function translateError(locale, error) {
  const message=String(error);
  return backendErrors[message] ? translate(locale,backendErrors[message]) : message;
}
