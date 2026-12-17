import test from 'node:test';
import assert from 'node:assert/strict';
import {messages, translate, translateError} from '../i18n.js';

test('Spanish and English cover the same UI keys', () => {
  assert.deepEqual(Object.keys(messages.es).sort(), Object.keys(messages.en).sort());
  for (const locale of ['es','en']) {
    for (const value of Object.values(messages[locale])) assert.ok(value.trim());
  }
});

test('known errors are localized and external errors remain intact', () => {
  assert.equal(translateError('en','Selecciona una colección existente.'),'Select an existing collection.');
  assert.equal(translateError('es','Selecciona una colección existente.'),'Selecciona una colección existente.');
  assert.equal(translateError('es','Connection refused'),'Connection refused');
  assert.equal(translate('es','send'),'Enviar');
});
