#!/usr/bin/env bash
# BOC 프로그램을 Solana devnet에 배포하는 스크립트입니다.
# 사용법: 저장소 맨 위 폴더에서  bash scripts/deploy.sh
set -euo pipefail
cd "$(dirname "$0")/.."

CLUSTER="${CLUSTER:-devnet}"            # 테스트할 때만 CLUSTER=localhost 로 바꿉니다
export PATH="$HOME/.local/share/solana/install/active_release/bin:$PATH"

say() { printf '\n== %s\n' "$*"; }

say "1/5 프로그램 열쇠 확인"
if [ ! -f program-keypair.json ]; then
  echo "program-keypair.json 파일이 없습니다."
  echo "처음 받은 boc-kit.zip 안에 들어 있습니다. 이 폴더로 끌어다 놓은 뒤 다시 실행하세요."
  echo "이 파일은 GitHub에 올리지 않는 비밀 파일입니다."
  exit 1
fi
PROGRAM_ID="$(solana-keygen pubkey program-keypair.json)"
echo "Program ID: $PROGRAM_ID"
if ! grep -q "$PROGRAM_ID" site/boc.js || ! grep -q "$PROGRAM_ID" program/src/lib.rs; then
  echo "경고: 사이트나 코드에 적힌 Program ID가 열쇠 파일과 다릅니다. 배포해도 동작하지 않습니다."
  exit 1
fi

say "2/5 Solana 도구 확인"
if ! command -v solana >/dev/null 2>&1; then
  sh -c "$(curl -sSfL https://release.anza.xyz/v4.4.2/install)"
  export PATH="$HOME/.local/share/solana/install/active_release/bin:$PATH"
fi
solana --version

say "3/5 배포용 지갑 준비 (wallet.json)"
[ -f wallet.json ] || solana-keygen new --no-bip39-passphrase --silent -o wallet.json
WALLET="$(solana-keygen pubkey wallet.json)"
echo "지갑 주소: $WALLET"

already_deployed() { solana program show "$PROGRAM_ID" -k wallet.json -u "$CLUSTER" >/dev/null 2>&1; }
low_balance() { solana balance "$WALLET" -u "$CLUSTER" | awk '{exit !($1 < 2.5)}'; }

if already_deployed; then
  say "이미 배포되어 있어서 건너뜁니다"
else
  say "4/5 테스트용 SOL 받기 (배포에 약 2 SOL 필요)"
  tries=0
  while low_balance; do
    solana airdrop 2 "$WALLET" -u "$CLUSTER" || true
    low_balance || break
    tries=$((tries + 1))
    if [ "$tries" -ge 2 ]; then
      echo
      echo "자동 지급이 막혔습니다. 아래 순서로 직접 받으세요."
      echo "  1) https://faucet.solana.com 을 엽니다"
      echo "  2) 네트워크를 Devnet으로 두고, 이 주소를 붙여 넣어 SOL을 받습니다: $WALLET"
      read -rp "받았으면 Enter를 누르세요 " _
      tries=0
    fi
  done
  say "5/5 배포"
  solana program deploy program/boc.so --program-id program-keypair.json -k wallet.json -u "$CLUSTER"
fi

say "배포 확인"
solana program show "$PROGRAM_ID" -k wallet.json -u "$CLUSTER"
echo
echo "완료. 사이트가 쓰는 Program ID: $PROGRAM_ID"
echo "Explorer: https://explorer.solana.com/address/$PROGRAM_ID?cluster=devnet"
echo
echo "중요: 사이트에서 'Create BOC token'을 가장 먼저 누른 지갑이 검증기관이 됩니다."
echo "배포 직후 본인 지갑으로 먼저 누르세요."
