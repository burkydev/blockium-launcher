import { reactive } from 'vue'

const errorState = reactive({
	errorModal: null,
	minecraftAuthErrorModal: null,
	offlineAccountModal: null,
	blockiumGateHandler: null,
	setErrorModal(ref) {
		this.errorModal = ref
	},
	setMinecraftAuthErrorModal(ref) {
		this.minecraftAuthErrorModal = ref
	},
	setOfflineAccountModal(ref) {
		this.offlineAccountModal = ref
	},
	/** Called when a feature needs a Blockium sign-in before it can continue. */
	setBlockiumGateHandler(handler) {
		this.blockiumGateHandler = handler
	},
	showOfflineAccount() {
		this.offlineAccountModal?.show()
	},
	showError(error, context, closable = true, source = null) {
		if (error.code === 'blockium_required') {
			if (this.blockiumGateHandler) {
				this.blockiumGateHandler()
			} else if (this.errorModal) {
				this.errorModal.show(error, context, closable, source)
			}
			return
		}
		if (error.code === 'not_logged_in') {
			this.offlineAccountModal?.show()
			return
		}
		if (error.code?.startsWith('minecraft_auth_') && this.minecraftAuthErrorModal) {
			this.minecraftAuthErrorModal.show(error)
			return
		}
		this.errorModal.show(error, context, closable, source)
	},
})

export function useError() {
	return errorState
}

export const handleSevereError = (error, context) => {
	useError().showError(error, context)
	console.error(error)
}
