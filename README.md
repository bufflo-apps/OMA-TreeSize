# OMA-TreeSize

## v3 (0.3.0) — folder size tree, split from BuffloExplorer

The TreeSize feature of BuffloExplorer v29 as its own app. FTP, SSH,
Dock, backup, BuildTest and bookmarks are not in this app — only
folder sizes.

- Pick a folder (Browse via kdialog/zenity, type a path, quick-pick
  Home/Downloads/…/mounted drives, or drop a folder on the window)
  and press **Scan**. Nothing scans automatically: a folder passed on
  the command line or dropped only prefills the path, and the
  previous result for a folder is shown from cache
  (`~/.local/share/omatreesize/treesize-cache/`) until you press
  Rescan.
- Background scan with a progress status panel (files/folders/bytes
  so far, current folder, indeterminate bar — no fake percent),
  Cancel button, and finished top-level folders appearing as partial
  results while the rest still scans. Completion/failure notices.
- Left: folder tree. Right: the selected folder's files & folders.
  Both sorted by size (also size ascending, name, file count) with
  size, % of the scan total and a bar. Filter box for the lists.
- **Largest files** tab: the biggest files found during the scan,
  biggest first, with a minimum-size choice.
- Open a file/folder, open its containing folder, copy its path, or
  scan a subfolder (right-click menu, double-click opens files).
- Delete means **Move to Trash** (freedesktop trash) after a preview
  and confirmation — never a permanent delete. The scan root itself
  and the home folder cannot be trashed from here.
- Memory caps from v1 (Settings): tree depth (default 8), children
  per folder (default 200), largest files kept (default 200), plus a
  total node budget. Sizes stay exact even where the displayed tree
  is cut, and the summary says when that happened. Symlinks are not
  followed; unreadable places are counted and reported.
- Pastel caramel tree-and-size-bars icon (no face-like elements),
  Cafe Caramel theme by default, 10 themes (Black, Dark Green, Navy,
  Dark Gray, Cafe Caramel, Light Gray, Slate Blue, Beige Pink,
  Lavender, Clean White), English by default / Korean saved, program
  name in the title bar only, File/Edit/Tools/Help menu, version in
  the footer.
- Settings: `~/.local/share/omatreesize/settings.json`.
- Target: Xubuntu 24.04, KDE, X11 (also builds on Arch). The folder
  picker uses kdialog or zenity if present; typing/dropping a path
  always works.

Check: bottom version `omatreesize-v3 · v0.3.0`; scan your home
folder and watch folders appear while it runs, then check the total,
% bars and Largest files; cancel a big scan; reopen the app and see
the previous result without a rescan; move a throwaway file to Trash
from the preview and restore it from the Trash.

## Build

```sh
./build-appimage.sh --install-deps --install
```

## 한국어

BuffloExplorer v29의 TreeSize 기능만 분리한 앱입니다. FTP·SSH·Dock·
백업·BuildTest·북마크는 들어 있지 않고 폴더 용량만 봅니다.

- 폴더를 고르고(찾아보기 kdialog/zenity, 경로 입력, 홈/다운로드 등
  빠른 선택, 창에 끌어다 놓기) **스캔**을 누릅니다. 자동으로
  스캔하지 않습니다: 명령줄이나 드롭으로 받은 폴더는 경로만 채우고,
  이전 결과는 다시 스캔하기 전까지 캐시
  (`~/.local/share/omatreesize/treesize-cache/`)로 보여줍니다.
- 백그라운드 스캔과 진행 상태창(파일/폴더/용량, 현재 폴더, 가짜
  % 없는 막대), 취소 버튼, 끝난 상위 폴더부터 부분 결과 표시.
  완료·실패 알림이 나옵니다.
- 왼쪽 폴더 트리, 오른쪽 선택 폴더의 파일·폴더. 둘 다 크기 순
  (작은 순·이름·파일 개수 정렬도 가능)으로 크기, 전체 대비 %,
  막대를 보여줍니다. 목록 필터가 있습니다.
- **큰 파일** 탭: 스캔 중 찾은 가장 큰 파일들을 큰 순으로,
  최소 크기 선택과 함께 보여줍니다.
- 파일/폴더 열기, 들어 있는 폴더 열기, 경로 복사, 하위 폴더 스캔
  (우클릭 메뉴, 파일 더블클릭 열기).
- 삭제는 미리보기와 확인 뒤 **휴지통 이동**(freedesktop trash)이며
  영구 삭제는 없습니다. 스캔 루트 자체와 홈 폴더는 여기서 휴지통으로
  보낼 수 없습니다.
- 메모리 상한(설정): 트리 깊이(기본 8), 폴더당 자식(기본 200),
  큰 파일 보관(기본 200), 전체 노드 예산. 표시 트리가 잘려도
  크기는 정확하고, 잘렸으면 요약에 표시합니다. 심볼릭 링크는
  따라가지 않고, 못 읽은 곳은 세어서 알려줍니다.
- 파스텔 카라멜 나무+크기 막대 아이콘(동물 얼굴 요소 없음), 기본
  Cafe Caramel, 테마 10종, 영어 기본/한국어 저장, 이름은
  타이틀바에만, 파일/편집/도구/도움말 메뉴, 하단 버전.
- 설정: `~/.local/share/omatreesize/settings.json`.

omatreesize-v3 · v0.3.0
