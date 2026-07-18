// Selectors below were confirmed against the live career.habr.com DOM
// (checked 2026-07-18). Habr can change their markup at any time without
// notice — that's the core fragility of not having a public apply API. If
// scraping/apply starts silently returning nothing, this is the first place
// to re-check.

/// Guest header always shows a "Войти" (Log in) control; it disappears once
/// authenticated. This works on any career.habr.com page, not just one route.
pub const IS_LOGGED_IN: &str = r#"
  const loginButtons = [...document.querySelectorAll('a,button')]
    .filter(el => el.textContent.trim() === 'Войти');
  return loginButtons.length === 0;
"#;

/// Scrapes the vacancy cards on a /vacancies listing page.
pub const SCRAPE_LISTING: &str = r#"
  const cards = [...document.querySelectorAll('[data-vacancy-card]')];
  return cards.map(card => {
    const id = card.getAttribute('data-vacancy-id') || '';
    const titleEl = card.querySelector('.vacancy-card__title-link');
    const companyEl = card.querySelector('.vacancy-card__company a');
    const salaryEl = card.querySelector('.vacancy-card__salary .basic-salary');
    const tags = [...card.querySelectorAll('.vacancy-card__meta .chip-with-icon__text')]
      .map(e => e.textContent.trim());
    const href = titleEl ? titleEl.getAttribute('href') : ('/vacancies/' + id);
    return {
      id,
      title: titleEl ? titleEl.textContent.trim() : '',
      url: 'https://career.habr.com' + href,
      company: companyEl ? companyEl.textContent.trim() : null,
      salary: salaryEl ? salaryEl.textContent.trim() : null,
      tags,
    };
  }).filter(v => v.id);
"#;

/// Run on a single vacancy detail page (`/vacancies/{id}`) to pull the full
/// description text.
pub const SCRAPE_DESCRIPTION: &str = r#"
  const el = document.querySelector('.vacancy-show') || document.querySelector('[class*="content-wrapper__main"]');
  return el ? el.textContent.replace(/\s+/g, ' ').trim().slice(0, 6000) : '';
"#;

/// Run on a vacancy detail page while logged in. Clicks the real "Откликнуться"
/// control (not the guest `#guest-response` anchor), fills a cover-letter
/// textarea if one appears, and submits. Returns
/// `{ success, needsReview, message }` — `needsReview: true` means the script
/// couldn't confidently confirm the outcome and a human should check
/// career.habr.com's "Мои отклики" page.
///
/// `%%COVER_LETTER%%` is replaced with a JSON-escaped string before injection.
pub const APPLY_TO_VACANCY: &str = r#"
  const coverLetter = %%COVER_LETTER%%;
  const sleep = (ms) => new Promise(r => setTimeout(r, ms));

  const alreadyApplied = document.body.textContent.includes('Вы откликнулись')
    || document.body.textContent.includes('Уже откликнулись');
  if (alreadyApplied) {
    return { success: true, needsReview: false, message: 'already applied (detected on page load)' };
  }

  const respondBtn = [...document.querySelectorAll('a,button')].find(el =>
    el.textContent.trim() === 'Откликнуться' && el.getAttribute('href') !== '#guest-response'
  );
  if (!respondBtn) {
    return { success: false, needsReview: true, message: 'apply button not found (markup may have changed, or resume/response already exists)' };
  }

  const textareasBefore = document.querySelectorAll('textarea').length;
  respondBtn.click();
  await sleep(1200);

  const textareas = [...document.querySelectorAll('textarea')];
  if (textareas.length > textareasBefore && coverLetter) {
    const ta = textareas[textareas.length - 1];
    const setter = Object.getOwnPropertyDescriptor(window.HTMLTextAreaElement.prototype, 'value').set;
    setter.call(ta, coverLetter);
    ta.dispatchEvent(new Event('input', { bubbles: true }));
    await sleep(300);
  }

  const submitBtn = [...document.querySelectorAll('button')].find(el => {
    const t = el.textContent.trim();
    return (t === 'Откликнуться' || t === 'Отправить' || t === 'Отправить отклик') && !el.disabled;
  });
  if (submitBtn) {
    submitBtn.click();
    await sleep(1500);
  }

  const success = document.body.textContent.includes('Вы откликнулись')
    || document.body.textContent.includes('Отклик отправлен')
    || document.body.textContent.includes('Уже откликнулись');

  if (success) {
    return { success: true, needsReview: false, message: 'confirmed via page text' };
  }
  return { success: false, needsReview: true, message: 'could not confirm outcome after clicking respond/submit' };
"#;
