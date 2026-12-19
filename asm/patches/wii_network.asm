.open "main.dol"
; appel fait a chaque image (net_hook_tramp est dans custom_funcs.asm)
.org 0x80062e60
bl net_hook_tramp

.close
