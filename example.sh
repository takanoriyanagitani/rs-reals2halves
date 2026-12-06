#!/bin/zsh

wsm="./reals2halves.wasm"

run_wasi() {
  mode=$1
	cat /dev/stdin |
		wasmtime \
      run \
      --env ENV_HALF_MODE="${mode}" \
			"${wsm}"
}

echo zero bf16
printf '\0\0\0\0' | run_wasi bf16 | xxd
echo

echo zero f16
printf '\0\0\0\0' | run_wasi f16 | xxd
echo

echo one bf16
printf '0000 803f' | xxd -r -ps | run_wasi bf16 | xxd
echo

echo one f16
printf '0000 803f' | xxd -r -ps | run_wasi f16 | xxd
echo

echo two bf16
printf '0000 0040' | xxd -r -ps | run_wasi bf16 | xxd
echo

echo two f16
printf '0000 0040' | xxd -r -ps | run_wasi f16 | xxd
echo

