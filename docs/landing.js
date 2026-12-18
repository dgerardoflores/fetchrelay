(() => {
  const elements = [...document.querySelectorAll('[data-en], [data-label-en]')];
  const spanish = elements.map(el => ({
    text: el.hasAttribute('data-en') ? el.textContent : null,
    label: el.getAttribute('aria-label')
  }));
  function setLanguage(language) {
    const lang = language === 'en' ? 'en' : 'es';
    document.documentElement.lang = lang;
    elements.forEach((el, i) => {
      if (el.hasAttribute('data-en')) el.textContent = lang === 'en' ? el.dataset.en : spanish[i].text;
      if (el.hasAttribute('data-label-en')) el.setAttribute('aria-label', lang === 'en' ? el.dataset.labelEn : spanish[i].label);
    });
    document.querySelectorAll('[data-lang]').forEach(button => {
      button.setAttribute('aria-pressed', String(button.dataset.lang === lang));
    });
    try { localStorage.setItem('fetchrelay-language', lang); } catch (_) {}
  }
  document.querySelectorAll('[data-lang]').forEach(button => {
    button.addEventListener('click', () => setLanguage(button.dataset.lang));
  });
  try { setLanguage(localStorage.getItem('fetchrelay-language') || 'es'); }
  catch (_) { setLanguage('es'); }
})();
