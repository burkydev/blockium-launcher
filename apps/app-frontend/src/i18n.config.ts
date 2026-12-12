import {
	buildLocaleMessages,
	createMessageCompiler,
	type CrowdinMessages,
	LOCALES,
} from '@modrinth/ui'
import englishUi from '@modrinth/ui/src/locales/en-US/index.json'
import { createI18n } from 'vue-i18n'

import englishApp from './locales/en-US/index.json'

/**
 * The launcher is shipped in Turkish only. `en-US` stays as the message
 * fallback so any untranslated key still renders readable text.
 */
export const APP_LOCALE = 'tr-TR'
const FALLBACK_LOCALE = 'en-US'

const localeUrls = import.meta.glob<string>('./locales/*/index.json', {
	eager: true,
	query: '?url',
	import: 'default',
})
const uiLocaleUrls = import.meta.glob<string>('../../../packages/ui/src/locales/*/index.json', {
	eager: true,
	query: '?url',
	import: 'default',
})

const i18n = createI18n({
	legacy: false,
	locale: FALLBACK_LOCALE,
	fallbackLocale: FALLBACK_LOCALE,
	messageCompiler: createMessageCompiler(),
	missingWarn: false,
	fallbackWarn: false,
	messages: buildLocaleMessages({
		'./app/en-US/index.json': { default: englishApp },
		'./ui/en-US/index.json': { default: englishUi },
	}),
})

const pendingLocales = new Map<string, Promise<Record<string, string>>>()
let localeRequest = 0

async function fetchMessages(url: string): Promise<CrowdinMessages> {
	const response = await fetch(url)
	if (!response.ok) throw new Error(`Could not load translations: ${response.status}`)
	return response.json()
}

async function loadLocaleMessages(locale: string): Promise<Record<string, string>> {
	let pending = pendingLocales.get(locale)
	if (!pending) {
		pending = Promise.all([
			fetchMessages(localeUrls[`./locales/${locale}/index.json`]),
			fetchMessages(uiLocaleUrls[`../../../packages/ui/src/locales/${locale}/index.json`]),
		])
			.then(
				([app, ui]) =>
					buildLocaleMessages({
						[`./app/${locale}/index.json`]: { default: app },
						[`./ui/${locale}/index.json`]: { default: ui },
					})[locale],
			)
			.finally(() => pendingLocales.delete(locale))
		pendingLocales.set(locale, pending)
	}
	return pending
}

/**
 * Applies the launcher locale. The requested locale is accepted for API
 * compatibility but ignored, because only `APP_LOCALE` is shipped.
 */
export async function setLocale(_requestedLocale?: string): Promise<void> {
	const request = ++localeRequest
	const locale = LOCALES.some((candidate) => candidate.code === APP_LOCALE)
		? APP_LOCALE
		: FALLBACK_LOCALE

	if (locale !== FALLBACK_LOCALE && !i18n.global.availableLocales.includes(locale)) {
		const messages = await loadLocaleMessages(locale)
		if (request !== localeRequest) return
		i18n.global.setLocaleMessage(locale, messages)
	}

	if (request !== localeRequest) return
	i18n.global.locale.value = locale
}

export default i18n
