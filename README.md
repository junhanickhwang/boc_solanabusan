# BOC (Busan OCCS Credit)

선박에 설치된 탄소포집장치(OCCS)의 포집 실적을 Solana에 기록하고, 검증되면 1톤 = 1 BOC 토큰으로 발행하고, 사용하면 소각(리타이어)하는 해커톤 MVP입니다.

- 사이트: Home, About, Console 세 페이지 (`site/`)
- 온체인 프로그램: Solana devnet용 Anchor 프로그램 (`program/`)
- 이 프로젝트는 데모입니다. 인증된 탄소크레딧이 아니며 규제 제출에 쓸 수 없습니다.

## 폴더 구조

| 폴더·파일 | 역할 |
| --- | --- |
| `site/` | 웹사이트 전체 (index.html, boc.js, hero.jpg). 빌드 과정이 없습니다. |
| `program/` | 프로그램 소스(`src/lib.rs`)와 빌드된 파일(`boc.so`) |
| `scripts/deploy.sh` | 프로그램을 devnet에 올리는 스크립트 |
| `scripts/test-program.js` | 프로그램만 따로 확인하는 테스트 |
| `vercel.json` | Vercel에게 `site/` 폴더를 그대로 올리라고 알려주는 설정 |

## 1. 사이트를 인터넷에 올리기 (GitHub + Vercel)

1. GitHub에서 **New repository**로 빈 저장소를 만듭니다. (README 추가 옵션은 끕니다)
2. 저장소 화면의 **uploading an existing file**을 눌러, 압축을 푼 폴더 안의 파일과 폴더를 전부 끌어다 놓고 **Commit changes**를 누릅니다.
3. vercel.com에 GitHub 계정으로 로그인하고 **Add New → Project**에서 방금 만든 저장소를 **Import**합니다.
4. 설정은 건드리지 않고 **Deploy**를 누릅니다. 1분 안에 `https://…vercel.app` 주소가 생깁니다.

이후에는 GitHub 저장소에 파일이 바뀔 때마다 Vercel이 알아서 사이트를 새로 올립니다.

## 2. 프로그램을 devnet에 올리기 (Codespaces)

사이트의 Console 버튼이 실제로 동작하려면 프로그램이 devnet에 있어야 합니다. 한 번만 하면 됩니다.

1. GitHub 저장소 화면에서 **Code → Codespaces → Create codespace on main**을 누릅니다.
2. 왼쪽 파일 목록에, 처음 받은 `boc-kit.zip` 안의 **`program-keypair.json`** 을 끌어다 놓습니다. 이 파일은 비밀 파일이라 GitHub에는 올라가지 않게 되어 있습니다.
3. 아래 터미널에 입력합니다.

   ```bash
   bash scripts/deploy.sh
   ```

4. 화면 안내를 따릅니다. 테스트용 SOL이 자동으로 안 오면 주소가 나오니, faucet.solana.com에서 devnet SOL을 받고 Enter를 누르면 됩니다. 배포에는 약 2 SOL이 듭니다.
5. 끝에 `완료`와 Explorer 링크가 나오면 성공입니다.

## 3. 처음 사용하는 순서

1. 사이트의 Console 페이지를 열고, Phantom 지갑을 **devnet**으로 바꾼 뒤 **Connect wallet**을 누릅니다.
2. **Create BOC token**을 가장 먼저, 본인 지갑으로 누릅니다. 이 지갑이 검증기관이 됩니다.
3. Register vessel → Submit report → Verify and mint → Retire credits 순서로 누릅니다.

## 4. 수정하고 다시 올리기

GitHub 저장소의 파일을 고치면 Vercel이 자동으로 다시 배포합니다. Claude에게 GitHub 연결(claude.ai 설정)을 해 두면 "이 문구 바꿔줘"처럼 요청해서 바로 반영할 수도 있습니다.

프로그램(`program/src/lib.rs`)을 고친 경우에는 다시 빌드해야 하므로 별도 작업이 필요합니다. 사이트만 고치는 경우에는 필요 없습니다.

## 주의

- `program-keypair.json`과 `wallet.json`은 절대 GitHub에 올리지 마세요. `.gitignore`가 막아주지만 직접 끌어다 놓는 업로드에는 적용되지 않으니 파일 이름을 확인하세요.
- 이 데모에서는 한 지갑이 선주와 검증기관을 겸합니다. 실제 서비스에서는 분리해야 합니다.
- 포집량은 검증기관을 신뢰하는 구조이고 센서 연동과 IMO 소유권 확인은 없습니다.
- 프로그램 ID는 `9wjbivekuFVQnaYC6cGhrJRfBip42gRo16bc6ZqXjUqF` 입니다.
