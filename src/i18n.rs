//! Catalogues d’interface natifs, indépendants du document.

pub const UI_LANGUAGES: [&str; 5] = ["fr", "en", "ja", "zh", "ko"];

pub const LANGUAGE_NAMES: [(&str, &str); 5] = [
    ("fr", "Français"),
    ("en", "English"),
    ("ja", "日本語"),
    ("zh", "简体中文"),
    ("ko", "한국어"),
];

/// Clé française -> [anglais, japonais, chinois simplifié, coréen].
pub const CATALOG: &[(&str, [&str; 4])] = &[
    ("Abandonner", ["Discard", "破棄", "放弃", "버리기"]),
    ("Activée", ["On", "オン", "开启", "켜짐"]),
    ("Aide", ["Help", "ヘルプ", "帮助", "도움말"]),
    ("Aller au titre", ["Go to heading", "見出しへ移動", "跳转到标题", "제목으로 이동"]),
    ("Annuler", ["Undo", "元に戻す", "撤销", "실행 취소"]),
    ("Annuler opération", ["Cancel", "キャンセル", "取消", "취소"]),
    ("Aperçu : {path}", ["Preview: {path}", "プレビュー: {path}", "预览：{path}", "미리보기: {path}"]),
    ("Aperçu HTML", ["HTML preview", "HTML プレビュー", "HTML 预览", "HTML 미리보기"]),
    ("Aperçu HTML généré", ["HTML preview generated", "HTML プレビューを生成しました", "已生成 HTML 预览", "HTML 미리보기를 생성했습니다"]),
    ("Aperçu · ↑↓ choisir · Entrée appliquer · Échap annuler", ["Preview · ↑↓ choose · Enter apply · Esc cancel", "プレビュー · ↑↓ 選択 · Enter 適用 · Esc キャンセル", "预览 · ↑↓ 选择 · Enter 应用 · Esc 取消", "미리보기 · ↑↓ 선택 · Enter 적용 · Esc 취소"]),
    ("Arborescence", ["File tree", "ファイルツリー", "文件树", "파일 트리"]),
    ("Article", ["Article", "記事", "文章", "문서"]),
    ("Atteindre ligne", ["Go to line", "行へ移動", "跳转到行", "줄로 이동"]),
    ("Aucun", ["None", "なし", "无", "없음"]),
    ("Aucun problème détecté", ["No issues found", "問題は見つかりませんでした", "未发现问题", "문제가 없습니다"]),
    ("Aucun résultat", ["No results", "結果がありません", "没有结果", "결과 없음"]),
    ("Aucune occurrence", ["No matches", "一致がありません", "没有匹配项", "일치 항목 없음"]),
    ("Autocomplétion", ["Completion", "自動補完", "自动补全", "자동 완성"]),
    ("Autocomplétion : {state}", ["Completion: {state}", "自動補完: {state}", "自动补全：{state}", "자동 완성: {state}"]),
    ("Automatique", ["Automatic", "自動", "自动", "자동"]),
    ("Bienvenue dans Gunterdown", ["Welcome to Gunterdown", "Gunterdown へようこそ", "欢迎使用 Gunterdown", "Gunterdown에 오신 것을 환영합니다"]),
    ("Buffers", ["Buffers", "開いている文書", "打开的文档", "열린 문서"]),
    ("Changer dossier", ["Change directory", "フォルダーを変更", "更改目录", "폴더 변경"]),
    ("Citation", ["Quote", "引用", "引用", "인용"]),
    ("Clair papier", ["Paper light", "ペーパーライト", "纸张浅色", "종이 밝은 테마"]),
    ("Code", ["Code", "コード", "代码", "코드"]),
    ("Coller", ["Paste", "貼り付け", "粘贴", "붙여넣기"]),
    ("Commencer avec un document vide", ["Start with an empty document", "空の文書で開始", "从空白文档开始", "빈 문서로 시작"]),
    ("Commenter", ["Toggle comment", "コメント切り替え", "切换注释", "주석 전환"]),
    ("Compléter", ["Complete", "補完", "补全", "자동 완성"]),
    ("Configuration", ["Configuration", "設定", "配置", "설정"]),
    ("Configuration rapide : réglages par défaut", ["Quick setup: default settings", "クイック設定：既定値", "快速配置：默认设置", "빠른 설정: 기본값"]),
    ("Configurer : langues, dictionnaire et modèles", ["Set up: languages, dictionary and templates", "設定：言語・辞書・テンプレート", "配置：语言、词典和模板", "설정: 언어, 사전 및 템플릿"]),
    ("Contraste élevé", ["High contrast", "ハイコントラスト", "高对比度", "고대비"]),
    ("Copier", ["Copy", "コピー", "复制", "복사"]),
    ("Corriger", ["Correct", "修正", "纠正", "교정"]),
    ("Couper", ["Cut", "切り取り", "剪切", "잘라내기"]),
    ("Demander à chaque nouveau document", ["Ask for each new document", "新規文書ごとに確認", "每次新建文档时询问", "새 문서마다 확인"]),
    ("Destination", ["Destination", "保存先", "目标路径", "저장 위치"]),
    ("Diagnostics", ["Diagnostics", "診断", "诊断", "진단"]),
    ("Dictionnaires", ["Dictionaries", "辞書", "词典", "사전"]),
    ("Dictionnaires FrequencyWords FR/EN/JA/ZH/KO · CC BY-SA 4.0.", ["FrequencyWords dictionaries FR/EN/JA/ZH/KO · CC BY-SA 4.0.", "FrequencyWords 辞書 FR/EN/JA/ZH/KO · CC BY-SA 4.0。", "FrequencyWords 词典 FR/EN/JA/ZH/KO · CC BY-SA 4.0。", "FrequencyWords 사전 FR/EN/JA/ZH/KO · CC BY-SA 4.0."]),
    ("Document envoyé à l'imprimante", ["Document sent to printer", "文書をプリンターに送信しました", "文档已发送到打印机", "문서를 프린터로 보냈습니다"]),
    ("Dossier", ["Directory", "フォルダー", "目录", "폴더"]),
    ("Dossier introuvable", ["Directory not found", "フォルダーが見つかりません", "找不到目录", "폴더를 찾을 수 없습니다"]),
    ("Dracula violet", ["Dracula purple", "ドラキュラパープル", "德古拉紫色", "드라큘라 보라색"]),
    ("Désactivée", ["Off", "オフ", "关闭", "꺼짐"]),
    ("Désindenter", ["Unindent", "インデントを解除", "减少缩进", "내어쓰기"]),
    ("Enregistrer", ["Save", "保存", "保存", "저장"]),
    ("Enregistrer sous", ["Save as", "名前を付けて保存", "另存为", "다른 이름으로 저장"]),
    ("Enregistrer sous…", ["Save as…", "名前を付けて保存…", "另存为…", "다른 이름으로 저장…"]),
    ("Enregistrer tout", ["Save all", "すべて保存", "全部保存", "모두 저장"]),
    ("Envoyer le texte à l'imprimante par défaut ?", ["Send text to the default printer?", "既定のプリンターに送信しますか？", "发送到默认打印机？", "기본 프린터로 보낼까요?"]),
    ("Erreur : {error}", ["Error: {error}", "エラー: {error}", "错误：{error}", "오류: {error}"]),
    ("Export : {path}", ["Export: {path}", "出力: {path}", "导出：{path}", "내보내기: {path}"]),
    ("Exporter", ["Export", "エクスポート", "导出", "내보내기"]),
    ("Exécutable", ["Executable", "実行ファイル", "可执行文件", "실행 파일"]),
    ("F2 : menus · Ctrl+S : enregistrer · Ctrl+X : quitter", ["F2: menus · Ctrl+S: save · Ctrl+X: quit", "F2: メニュー · Ctrl+S: 保存 · Ctrl+X: 終了", "F2: 菜单 · Ctrl+S: 保存 · Ctrl+X: 退出", "F2: 메뉴 · Ctrl+S: 저장 · Ctrl+X: 종료"]),
    ("Fermer", ["Close", "閉じる", "关闭", "닫기"]),
    ("Fermez le buffer avant de supprimer ce fichier", ["Close the buffer before deleting this file", "削除する前に文書を閉じてください", "删除前请关闭此文档", "파일을 삭제하기 전에 문서를 닫으세요"]),
    ("Fermez les buffers de ce dossier avant de le renommer", ["Close this directory's buffers before renaming it", "名前を変更する前にフォルダー内の文書を閉じてください", "重命名前请关闭此目录中的文档", "폴더 이름을 바꾸기 전에 해당 문서를 닫으세요"]),
    ("Fichier", ["File", "ファイル", "文件", "파일"]),
    ("Fichier de plus de 5 Mo. Ouvrir ?", ["File larger than 5 MB. Open?", "5 MB を超えるファイルを開きますか？", "文件大于 5 MB。打开？", "5 MB보다 큰 파일입니다. 열까요?"]),
    ("Fichier enregistré", ["File saved", "保存しました", "文件已保存", "파일을 저장했습니다"]),
    ("Filtre regex", ["Regex filter", "正規表現フィルター", "正则筛选", "정규식 필터"]),
    ("Format", ["Format", "形式", "格式", "형식"]),
    ("Front-matter", ["Front matter", "メタデータ", "元数据", "메타데이터"]),
    ("Importer", ["Import", "インポート", "导入", "가져오기"]),
    ("Importer (.txt, .org, .rst)", ["Import (.txt, .org, .rst)", "インポート (.txt, .org, .rst)", "导入 (.txt, .org, .rst)", "가져오기 (.txt, .org, .rst)"]),
    ("Imprimer", ["Print", "印刷", "打印", "인쇄"]),
    ("Indenter", ["Indent", "インデント", "增加缩进", "들여쓰기"]),
    ("Insérer date", ["Insert date", "日付を挿入", "插入日期", "날짜 삽입"]),
    ("Insérer image", ["Insert image", "画像を挿入", "插入图片", "이미지 삽입"]),
    ("Insérer lien", ["Insert link", "リンクを挿入", "插入链接", "링크 삽입"]),
    ("Insérer un template d'article ?", ["Insert article template?", "記事テンプレートを挿入しますか？", "插入文章模板？", "문서 템플릿을 삽입할까요?"]),
    ("Lancer directement · configurer plus tard dans Préférences", ["Start now · configure later in Preferences", "今すぐ開始 · 設定は後で変更", "直接启动 · 稍后在偏好设置中配置", "바로 시작 · 환경 설정에서 나중에 구성"]),
    ("Langue", ["Completion language", "補完言語", "补全语言", "자동 완성 언어"]),
    ("Langue de l’interface", ["Interface language", "表示言語", "界面语言", "화면 언어"]),
    ("Langue du document et dictionnaire", ["Document language and dictionary", "文書の言語と辞書", "文档语言和词典", "문서 언어 및 사전"]),
    ("Le fichier a changé sur disque. Écraser ?", ["File changed on disk. Overwrite?", "ファイルが外部で変更されました。上書きしますか？", "文件已在外部修改。覆盖？", "파일이 외부에서 변경되었습니다. 덮어쓸까요?"]),
    ("Ligne", ["Line", "行", "行", "줄"]),
    ("Légende image", ["Image caption", "画像の説明", "图片说明", "이미지 설명"]),
    ("Manuel", ["Manual", "マニュアル", "使用手册", "사용 설명서"]),
    ("Manuel Gunterdown", ["Gunterdown manual", "Gunterdown マニュアル", "Gunterdown 使用手册", "Gunterdown 사용 설명서"]),
    ("Mode focus", ["Focus mode", "集中モード", "专注模式", "집중 모드"]),
    ("Modifications non enregistrées", ["Unsaved changes", "未保存の変更", "未保存的更改", "저장하지 않은 변경 사항"]),
    ("Modèles d’article", ["Article templates", "記事テンプレート", "文章模板", "문서 템플릿"]),
    ("Mon article", ["My article", "記事のタイトル", "我的文章", "내 문서"]),
    ("Mots inconnus", ["Unknown words", "未知の単語", "未知词语", "알 수 없는 단어"]),
    ("Multi-fichiers", ["Find in files", "ファイル内を検索", "在文件中搜索", "파일에서 찾기"]),
    ("Non", ["No", "いいえ", "否", "아니요"]),
    ("Nord boréal", ["Nord boreal", "ノルド", "北欧", "노르드"]),
    ("Nouveau", ["New", "新規", "新建", "새로 만들기"]),
    ("Nouveau document", ["New document", "新規文書", "新建文档", "새 문서"]),
    ("Nouveau dossier", ["New directory", "新規フォルダー", "新建目录", "새 폴더"]),
    ("Nouveau fichier", ["New file", "新規ファイル", "新建文件", "새 파일"]),
    ("Numéros de ligne", ["Line numbers", "行番号", "行号", "줄 번호"]),
    ("Occurrence trouvée", ["Match found", "一致が見つかりました", "找到匹配项", "일치 항목을 찾았습니다"]),
    ("Océan bleu", ["Ocean blue", "オーシャンブルー", "海洋蓝色", "바다 파란색"]),
    ("Orthographe", ["Spelling", "スペルチェック", "拼写检查", "맞춤법 검사"]),
    ("Orthographe disponible pour fr/en", ["Spelling available for fr/en", "スペルチェックは fr/en に対応しています", "拼写检查支持 fr/en", "맞춤법 검사는 fr/en을 지원합니다"]),
    ("Oui", ["Yes", "はい", "是", "예"]),
    ("Outils", ["Tools", "ツール", "工具", "도구"]),
    ("Ouvrez ce fichier dans votre navigateur.\nF6 régénère l'aperçu à partir du buffer courant.", ["Open this file in your browser.\nF6 regenerates the preview from the current buffer.", "ブラウザーでこのファイルを開いてください。\nF6 で現在の文書からプレビューを再生成します。", "请在浏览器中打开此文件。\n按 F6 从当前文档重新生成预览。", "브라우저에서 이 파일을 여세요.\nF6으로 현재 문서의 미리보기를 다시 생성합니다."]),
    ("Ouvrir", ["Open", "開く", "打开", "열기"]),
    ("Ouvrir…", ["Open…", "開く…", "打开…", "열기…"]),
    ("Par Zeima · Licence MIT", ["By Zeima · MIT License", "作者 Zeima · MIT ライセンス", "作者 Zeima · MIT 许可", "제작 Zeima · MIT 라이선스"]),
    ("Portée", ["Scope", "範囲", "范围", "범위"]),
    ("Première occurrence", ["First match", "最初の一致", "第一个匹配项", "첫 번째 일치 항목"]),
    ("Précédent", ["Previous", "前へ", "上一个", "이전"]),
    ("Préférences", ["Preferences", "設定", "偏好设置", "환경 설정"]),
    ("Quitter", ["Quit", "終了", "退出", "종료"]),
    ("Raccourcis", ["Shortcuts", "ショートカット", "快捷键", "단축키"]),
    ("Recherche", ["Search", "検索", "搜索", "검색"]),
    ("Recherche : {query}", ["Search: {query}", "検索: {query}", "搜索：{query}", "검색: {query}"]),
    ("Recherche multi-fichiers", ["Find in files", "ファイル内を検索", "在文件中搜索", "파일에서 찾기"]),
    ("Rechercher", ["Find", "検索", "查找", "찾기"]),
    ("Rechercher (\\r regex, \\c casse)", ["Find (\\r regex, \\c case)", "検索 (\\r 正規表現, \\c 大小文字)", "查找 (\\r 正则, \\c 区分大小写)", "찾기 (\\r 정규식, \\c 대소문자)"]),
    ("Remplacer", ["Replace", "置換", "替换", "바꾸기"]),
    ("Remplacer par", ["Replace with", "置換後の文字列", "替换为", "바꿀 내용"]),
    ("Remplacer {path} ?", ["Replace {path}?", "{path} を置き換えますか？", "替换 {path}？", "{path} 파일을 덮어쓸까요?"]),
    ("Renommer", ["Rename", "名前を変更", "重命名", "이름 바꾸기"]),
    ("Renuméroter", ["Renumber headings", "見出し番号を更新", "重新编号", "제목 번호 갱신"]),
    ("Restaurer le document récupéré ?", ["Restore recovered document?", "復元した文書を開きますか？", "恢复文档？", "복구된 문서를 불러올까요?"]),
    ("Restaurer le fichier de récupération ?", ["Restore recovery copy?", "復元用コピーを読み込みますか？", "恢复备份副本？", "복구 사본을 불러올까요?"]),
    ("Retour visuel", ["Soft wrap", "折り返し", "自动折行", "자동 줄 바꿈"]),
    ("Récents", ["Recent files", "最近のファイル", "最近的文件", "최근 파일"]),
    ("Résultats (1000 maximum)", ["Results (up to 1000)", "結果（最大 1000 件）", "结果（最多 1000 条）", "결과 (최대 1000개)"]),
    ("Résumé", ["Summary", "概要", "摘要", "요약"]),
    ("Rétablir", ["Redo", "やり直す", "重做", "다시 실행"]),
    ("Section H2", ["H2 heading", "見出し H2", "二级标题", "H2 제목"]),
    ("Section H3", ["H3 heading", "見出し H3", "三级标题", "H3 제목"]),
    ("Section courante", ["Current section", "現在のセクション", "当前章节", "현재 구역"]),
    ("Solarized sombre", ["Solarized dark", "Solarized ダーク", "Solarized 深色", "Solarized 어두운 테마"]),
    ("Sombre classique", ["Classic dark", "クラシックダーク", "经典深色", "기본 어두운 테마"]),
    ("Sommaire", ["Table of contents", "目次", "目录", "목차"]),
    ("Statistiques", ["Statistics", "統計", "统计", "통계"]),
    ("Suggestions", ["Suggestions", "候補", "建议", "제안"]),
    ("Suivant", ["Next", "次へ", "下一个", "다음"]),
    ("Supprimer {path} ?", ["Delete {path}?", "{path} を削除しますか？", "删除 {path}？", "{path} 파일을 삭제할까요?"]),
    ("Tab : suggestion / arborescence\nShift+flèches : sélection\nAlt+B : changer de buffer", ["Tab: suggestion / file tree\nShift+arrows: selection\nAlt+B: switch buffer", "Tab: 候補 / ツリー\nShift+矢印: 選択\nAlt+B: 文書切り替え", "Tab: 建议 / 文件树\nShift+方向键: 选择\nAlt+B: 切换文档", "Tab: 제안 / 파일 트리\nShift+방향키: 선택\nAlt+B: 문서 전환"]),
    ("Tab : valider · Échap", ["Tab: accept · Esc", "Tab: 決定 · Esc", "Tab: 确认 · Esc", "Tab: 선택 · Esc"]),
    ("Tableau", ["Table", "表", "表格", "표"]),
    ("Tags (virgules)", ["Tags (comma separated)", "タグ（カンマ区切り）", "标签（逗号分隔）", "태그 (쉼표로 구분)"]),
    ("Template", ["Template", "テンプレート", "模板", "템플릿"]),
    ("Template complet", ["Full template", "完全なテンプレート", "完整模板", "전체 템플릿"]),
    ("Template minimal", ["Minimal template", "最小テンプレート", "简洁模板", "간단한 템플릿"]),
    ("Terminal trop petit", ["Terminal too small", "端末が小さすぎます", "终端窗口太小", "터미널 창이 너무 작습니다"]),
    ("Texte / alt", ["Text / alt", "テキスト / 代替テキスト", "文字 / 替代文字", "텍스트 / 대체 텍스트"]),
    ("Thème appliqué : {theme}", ["Theme applied: {theme}", "テーマを適用しました: {theme}", "已应用主题：{theme}", "테마 적용: {theme}"]),
    ("Thème dark", ["Dark theme", "ダークテーマ", "深色主题", "어두운 테마"]),
    ("Thème light", ["Light theme", "ライトテーマ", "浅色主题", "밝은 테마"]),
    ("Thème solarized", ["Solarized theme", "Solarized テーマ", "Solarized 主题", "Solarized 테마"]),
    ("Thèmes", ["Themes", "テーマ", "主题", "테마"]),
    ("Titre", ["Title", "タイトル", "标题", "제목"]),
    ("Titres", ["Headings", "見出し", "标题", "제목"]),
    ("Toujours insérer le modèle", ["Always insert the template", "常にテンプレートを挿入", "始终插入模板", "항상 템플릿 삽입"]),
    ("Tout sélectionner", ["Select all", "すべて選択", "全选", "모두 선택"]),
    ("Toutes les occurrences", ["All matches", "すべての一致", "所有匹配项", "모든 일치 항목"]),
    ("Tri", ["Sort", "並べ替え", "排序", "정렬"]),
    ("URL / chemin", ["URL / path", "URL / パス", "URL / 路径", "URL / 경로"]),
    ("Vide", ["Blank", "空白", "空白", "빈 문서"]),
    ("Vérification Markdown", ["Markdown check", "Markdown チェック", "Markdown 检查", "Markdown 검사"]),
    ("Vérifier Markdown", ["Check Markdown", "Markdown を確認", "检查 Markdown", "Markdown 검사"]),
    ("absent", ["missing", "なし", "未找到", "없음"]),
    ("aspell n'est pas installé", ["aspell is not installed", "aspell がインストールされていません", "未安装 aspell", "aspell이 설치되지 않았습니다"]),
    ("lpr n'est pas installé", ["lpr is not installed", "lpr がインストールされていません", "未安装 lpr", "lpr이 설치되지 않았습니다"]),
    ("{count} remplacement(s)", ["{count} replacement(s)", "{count} 件を置換", "已替换 {count} 处", "{count}개 바꿈"]),
    ("{words} mots\n{chars} caractères\n{lines} lignes", ["{words} words\n{chars} characters\n{lines} lines", "{words} 語\n{chars} 文字\n{lines} 行", "{words} 个词\n{chars} 个字符\n{lines} 行", "단어 {words}개\n문자 {chars}개\n{lines}줄"]),
    ("À propos", ["About", "このアプリについて", "关于", "정보"]),
    ("Échap : retour", ["Esc: back", "Esc: 戻る", "Esc: 返回", "Esc: 뒤로"]),
    ("Écriture", ["Writable", "書き込み可能", "可写", "쓰기 가능"]),
    ("Éditeur Markdown en Rust (TUI).", ["Markdown editor in Rust (TUI).", "Rust 製 Markdown エディター（TUI）。", "Rust 编写的 Markdown 编辑器（TUI）。", "Rust로 만든 Markdown 편집기(TUI)."]),
    ("Édition", ["Edit", "編集", "编辑", "편집"]),
    ("↑↓ Entrée Échap", ["↑↓ Enter Esc", "↑↓ Enter 決定 Esc 戻る", "↑↓ Enter 确认 Esc 返回", "↑↓ Enter 선택 Esc 뒤로"]),
    ("Palette de commandes", ["Command palette", "コマンドパレット", "命令面板", "명령 팔레트"]),
    ("Basculer le mode Code", ["Toggle Code mode", "コードモードを切り替え", "切换代码模式", "코드 모드 전환"]),
    ("Choisir le langage", ["Choose language", "言語を選択", "选择语言", "언어 선택"]),
    ("Nouveau fichier de code", ["New code file", "新しいコードファイル", "新建代码文件", "새 코드 파일"]),
    ("Exécuter / Compiler", ["Run / compile", "実行 / コンパイル", "运行 / 编译", "실행 / 컴파일"]),
    ("Mode Code", ["Code mode", "コードモード", "代码模式", "코드 모드"]),
    ("Mode Markdown", ["Markdown mode", "Markdown モード", "Markdown 模式", "Markdown 모드"]),
    ("Langage", ["Language", "言語", "语言", "언어"]),
    ("Exécution", ["Run", "実行", "运行", "실행"]),
    ("Compilation", ["Compile", "コンパイル", "编译", "컴파일"]),
    ("Exécution terminée", ["Run completed", "実行完了", "运行完成", "실행 완료"]),
    ("Échec de l'exécution", ["Run failed", "実行に失敗しました", "运行失败", "실행 실패"]),
    ("Enregistrer avant d'exécuter ?", ["Save before running?", "実行前に保存しますか？", "运行前保存？", "실행하기 전에 저장할까요?"]),
    ("Ce fichier n'est pas exécutable", ["This file cannot be run", "このファイルは実行できません", "此文件不可运行", "이 파일은 실행할 수 없습니다"]),
    ("Rechercher une commande", ["Search a command", "コマンドを検索", "搜索命令", "명령 검색"]),
    ("Mode d'édition", ["Edit mode", "編集モード", "编辑模式", "편집 모드"]),
    ("F2 : menus · Ctrl+P : commandes · Ctrl+S : enregistrer · Ctrl+X : quitter", ["F2: menus · Ctrl+P: commands · Ctrl+S: save · Ctrl+X: quit", "F2: メニュー · Ctrl+P: コマンド · Ctrl+S: 保存 · Ctrl+X: 終了", "F2: 菜单 · Ctrl+P: 命令 · Ctrl+S: 保存 · Ctrl+X: 退出", "F2: 메뉴 · Ctrl+P: 명령 · Ctrl+S: 저장 · Ctrl+X: 종료"]),
    ("Catppuccin Latte", ["Catppuccin Latte", "Catppuccin Latte", "Catppuccin Latte", "Catppuccin Latte"]),
    ("Catppuccin Frappé", ["Catppuccin Frappé", "Catppuccin Frappé", "Catppuccin Frappé", "Catppuccin Frappé"]),
    ("Catppuccin Macchiato", ["Catppuccin Macchiato", "Catppuccin Macchiato", "Catppuccin Macchiato", "Catppuccin Macchiato"]),
    ("Catppuccin Mocha", ["Catppuccin Mocha", "Catppuccin Mocha", "Catppuccin Mocha", "Catppuccin Mocha"]),
];

pub const ALIASES: &[(&str, &str)] = &[
    ("empty", "Aucun résultat"),
    ("help", "Aide"),
    ("quit", "Quitter"),
    ("save", "Enregistrer"),
    ("saved", "Fichier enregistré"),
    ("unsaved", "Modifications non enregistrées"),
];

/// Traduit un libellé ou un modèle ; le texte technique inconnu est conservé.
pub fn translate(key: &str, lang: &str, values: &[(&str, String)]) -> String {
    let key = ALIASES
        .iter()
        .find(|(alias, _)| *alias == key)
        .map(|(_, target)| *target)
        .unwrap_or(key);
    let mut translated = if key == "Annuler opération" {
        "Annuler"
    } else {
        key
    };
    if lang != "fr" {
        if let Some(index) = CATALOG.iter().position(|(candidate, _)| *candidate == key) {
            let languages = CATALOG[index].1;
            translated = match lang {
                "en" => languages[0],
                "ja" => languages[1],
                "zh" => languages[2],
                "ko" => languages[3],
                _ => translated,
            };
        }
    }
    if values.is_empty() {
        return translated.to_string();
    }
    let mut result = translated.to_string();
    for (name, value) in values {
        result = result.replace(&format!("{{{name}}}"), value);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn placeholders(text: &str) -> Vec<String> {
        let mut result = Vec::new();
        let mut rest = text;
        while let Some(start) = rest.find('{') {
            rest = &rest[start + 1..];
            let Some(end) = rest.find('}') else {
                break;
            };
            result.push(rest[..end].to_string());
            rest = &rest[end + 1..];
        }
        result.sort();
        result
    }

    #[test]
    fn catalog_placeholders_match_translations() {
        for (key, translations) in CATALOG {
            for translation in translations {
                assert_eq!(placeholders(key), placeholders(translation), "{key}");
            }
        }
        assert!(CATALOG.len() >= 175);
    }

    #[test]
    fn aliases_and_language_names_translate() {
        assert_eq!(translate("save", "fr", &[]), "Enregistrer");
        assert_eq!(translate("save", "en", &[]), "Save");
        assert_eq!(translate("Annuler opération", "fr", &[]), "Annuler");
        assert_eq!(translate("Annuler opération", "en", &[]), "Cancel");
        assert_eq!(
            translate("Recherche : {query}", "fr", &[("query", "test".into())]),
            "Recherche : test"
        );
        assert_eq!(LANGUAGE_NAMES.len(), 5);
    }
}
