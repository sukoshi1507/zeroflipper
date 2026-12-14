// SPDX-License-Identifier: MIT
//! Japanese and Simplified Chinese. The code is written with French and English side by side (`Lang::pick`); the
//! other languages are looked up here from the English text. A test reads the sources and fails if a text is missing.
//! Names of tables, of kinds of music and the words painted on the tables stay as they are.

/// English, Japanese, Chinese.
pub const TEXTS: &[(&str, &str, &str)] = &[
    // the title and its cards
    ("*** THE NEON PINBALL ***", "*** ネオン・ピンボール ***", "*** 霓虹弹珠台 ***"),
    ("ZEROSTACK PRESENTS", "ZEROSTACK プレゼンツ", "ZEROSTACK 出品"),
    ("a pinball for the CardputerZero", "CardputerZero のピンボール", "CardputerZero 上的弹珠台"),
    ("HIGH SCORE", "ハイスコア", "最高分"),
    ("Z / M: choose the table", "Z / M：台を選ぶ", "Z / M：选择球台"),
    ("Flippers: Z on the left, M right", "フリッパー：左は Z、右は M", "挡板：左 Z，右 M"),
    ("Space: hold, then launch the ball", "スペース：長押しして発射", "空格：按住后松开发球"),
    ("B nudge  P pause  S sound  F flashes", "B 揺らす P 一時停止 S 音 F 光", "B 摇台 P 暂停 S 声音 F 闪光"),
    ("T piece  G genre  I real knocks", "T 曲 G ジャンル I 本体を叩く", "T 换曲 G 曲风 I 敲击机身"),
    ("T another piece  G kind of music", "T 次の曲  G 音楽ジャンル", "T 换一首  G 音乐风格"),
    ("Z-E-R-O letters: multiplier", "Z-E-R-O の文字：倍率アップ", "点亮 Z-E-R-O：倍数提升"),
    ("Hole and spinner: one letter", "穴とスピナー：文字を一つ点灯", "球洞和转轮：点亮一个字母"),
    ("Blinking letter: skill shot", "点滅する文字：スキルショット", "闪烁的字母：技巧发球"),
    ("All six targets down: jackpot", "的を六つ全部倒す：ジャックポット", "击倒全部六个靶：大奖"),
    ("Left hole twice: MULTIBALL", "左の穴に二回：マルチボール", "左侧球洞两次：多球"),
    ("During multiball: super jackpot", "マルチボール中：超ジャックポット", "多球时：超级大奖"),
    ("Left targets: kickback lit again", "左の的：キックバック復活", "左侧靶：重新启用回弹"),
    ("Chain your shots: combos", "ショットをつなげてコンボ", "连续命中：连击"),
    ("SPACE PLAY  Z/M TABLES  S SOUND  F2 LANGUAGE  ESC QUIT", "スペース 開始  Z/M 台  S 音  F2 言語  ESC 終了", "空格 开始  Z/M 球台  S 声音  F2 语言  ESC 退出"),
    (
        "     ZEROFLIPPER...  THE NEON PINBALL THAT FITS IN YOUR POCKET!  THREE FLIPPERS, THREE BUMPERS, A SPINNER AND A HOLE THAT KEEPS YOUR BALLS...  SHAKE THE TABLE, BUT BEWARE OF THE TILT!  NOW SHOWING: ZERO ODYSSEY, A SPACE OPERA IN THREE ACTS, ZERO ARCADE, BRICKS AND BIG PIXELS, ZERO CLUB, A RECORD TURNING IN THE SMOKE, ZERO LEGENDS, A DRAGON UNDER THE MOON, AND ZERO STAGE, WORK UP THE CROWD...  HIT SPACE!     ",
        "     ZEROFLIPPER...　ポケットに入るネオン・ピンボール！　台を揺らせ、でもティルトに注意！　本日の演目：ZERO ODYSSEY 三幕のスペースオペラ、ZERO ARCADE ブロックと大きなドット、ZERO CLUB 煙の中で回るレコード、ZERO LEGENDS 月下のドラゴン、そして ZERO STAGE 会場を盛り上げろ...　スペースを押せ！     ",
        "     ZEROFLIPPER...　装进口袋的霓虹弹珠台！　尽管摇台，但小心犯规！　今晚上演：ZERO ODYSSEY 三幕太空歌剧，ZERO ARCADE 砖块与大像素，ZERO CLUB 烟雾中旋转的唱片，ZERO LEGENDS 月下巨龙，还有 ZERO STAGE 点燃全场...　按空格开始！     ",
    ),
    // the choice of the table
    ("CHOOSE YOUR TABLE", "台を選んでください", "请选择球台"),
    ("BEST", "最高", "纪录"),
    ("MUSIC", "音楽", "音乐"),
    ("Z / M: other table", "Z / M：台を変える", "Z / M：切换球台"),
    ("SPACE: PLAY", "スペース：開始", "空格：开始"),
    ("Sunset and neon tubes", "夕焼けとネオン管", "落日与霓虹灯管"),
    ("Two balls in the hole:", "穴に二球入れると", "两球入洞"),
    ("the multiball", "マルチボール", "触发多球"),
    ("A space opera in three acts", "三幕のスペースオペラ", "三幕太空歌剧"),
    ("The squadron, the jump, then", "編隊、跳躍、そして", "舰队、跃迁，然后是"),
    ("the fortress and the finale", "要塞と大団円", "要塞与终章"),
    ("Big pixels from the arcade", "ゲーセンの大きなドット", "街机大像素"),
    ("A wall of bricks to break,", "ブロックの壁を崩せ", "打碎砖墙，"),
    ("warp pipes, a mystery slot", "ワープ土管と謎のスロット", "传送管道与神秘转盘"),
    ("An Art Deco jazz club", "アール・デコのジャズクラブ", "装饰艺术爵士俱乐部"),
    ("The record turns and takes", "回るレコードが球を運ぶ", "旋转的唱片带着球走，"),
    ("the ball; play the keys", "鍵盤を奏でよう", "还能弹奏琴键"),
    ("A forest of old tales", "古い伝説の森", "古老传说的森林"),
    ("Light the standing stones,", "立石のルーンを灯し", "点亮巨石，"),
    ("then face the dragon", "ドラゴンに挑め", "然后迎战巨龙"),
    ("A concert, loud and bright", "ライブの夜", "演唱会之夜"),
    ("Work up the crowd:", "会場を盛り上げろ", "点燃全场："),
    ("speakers, spotlight, encore", "スピーカー、照明、アンコール", "音箱、追光灯、返场"),
    // the game
    ("BALL", "ボール", "球"),
    ("MULTIBALL", "マルチボール", "多球"),
    ("SAVER", "セーブ", "保球"),
    ("P: resume   H: help   Esc: title", "P：再開   H：ヘルプ   Esc：タイトル", "P：继续   H：帮助   Esc：标题"),
    ("Space: again   Esc: title", "スペース：もう一度   Esc：タイトル", "空格：再来一局   Esc：标题"),
    ("Space: again", "スペース：もう一度", "空格：再来一局"),
    ("Esc: title", "Esc：タイトル", "Esc：标题"),
    ("HOLD SPACE, THEN LET GO", "スペースを長押しして離す", "按住空格，然后松开"),
    ("MULTIBALL!", "マルチボール！", "多球！"),
    ("SKILL SHOT!", "ナイス発射！", "神准发球！"),
    ("VICTORY!", "勝利！", "胜利！"),
    ("BALL SAVED!", "ボールセーブ！", "保球成功！"),
    ("BALL LOST", "ボールロスト", "丢球"),
    ("MULTIPLIER UP", "倍率アップ", "倍数提升"),
    ("BALL LOCKED", "ボールロック", "球已锁定"),
    ("KICKBACK LIT", "キックバック復活", "回弹已启用"),
    ("TILT WARNING", "ティルト注意", "小心犯规"),
    // Odyssey
    // never shown: in these two the number is wrapped, see space.rs
    ("ACT", "幕", "幕"),
    ("ACT II", "第二幕", "第二幕"),
    ("ACT III", "第三幕", "第三幕"),
    ("THE FINALE!", "大団円！", "终章！"),
    ("SHIELDS DOWN!", "シールド破壊！", "护盾已击破！"),
    ("DOCKED", "ドッキング", "对接成功"),
    ("FINALE: HIT THE CORE!", "大団円：コアを撃て！", "终章：攻击核心！"),
    ("SQUADRON", "編隊", "舰队"),
    ("HYPERSPACE JUMP", "超空間ジャンプ", "超空间跃迁"),
    ("THE CORE IS BARE!", "コアが丸裸だ！", "核心暴露！"),
    ("SHIELDS", "シールド", "护盾"),
    ("THE END", "おしまい", "剧终"),
    ("A PINBALL PICTURE", "ピンボール映画", "一部弹珠电影"),
    ("AT THE CONTROLS: YOU", "操縦：あなた", "驾驶：你"),
    ("ACTS PLAYED", "上演した幕", "演出幕数"),
    ("FINALES PLAYED", "到達した大団円", "达成终章"),
    ("THE BALL: AS ITSELF", "ボール役：ボール本人", "球：本色出演"),
    ("NO STAR WAS HARMED", "星は傷ついていません", "没有星星受到伤害"),
    // Arcade
    ("BONUS STAGE: BRICKS x2", "ボーナス面：ブロック x2", "奖励关：砖块 x2"),
    ("LEVEL", "レベル", "关卡"),
    ("BRICKS", "ブロック", "砖块"),
    ("LEVEL REACHED", "到達レベル", "到达关卡"),
    ("SURPRISE", "サプライズ", "惊喜"),
    ("SURPRISE: MULTIPLIER UP", "サプライズ：倍率アップ", "惊喜：倍数提升"),
    ("SURPRISE: KICKBACK LIT", "サプライズ：キックバック", "惊喜：回弹启用"),
    ("SURPRISE: BOMB!", "サプライズ：爆弾！", "惊喜：炸弹！"),
    // Club
    ("JAM SESSION: KEYS 1000", "セッション中：鍵盤 1000", "即兴合奏：琴键 1000"),
    ("KEYBOARD LIT: TO THE BAR!", "鍵盤点灯：バーへ！", "琴键全亮：去吧台！"),
    ("LIGHT THE KEYBOARD", "鍵盤を灯せ", "点亮琴键"),
    ("Thank you, and good night.", "ありがとう、おやすみ。", "谢谢光临，晚安。"),
    ("TO THE BAR!", "バーへ！", "去吧台！"),
    ("SOLO !", "ソロ！", "独奏！"),
    ("A ROUND: THE RECORD TURNS BACK", "一杯どうぞ：レコード逆回転", "喝一杯：唱片倒转"),
    // Legends
    ("THE HOARD: STONES 1000", "財宝タイム：立石 1000", "宝藏时刻：巨石 1000"),
    ("STRIKE THE DRAGON", "ドラゴンを撃て", "攻击巨龙"),
    ("WAKE THE RUNES", "ルーンを目覚めさせろ", "唤醒符文"),
    ("DRAGONS BEATEN:", "倒したドラゴン：", "击败巨龙："),
    ("...and the forest slept again.", "...そして森はまた眠った。", "...森林再次沉睡。"),
    ("THE DRAGON!", "ドラゴン！", "巨龙！"),
    ("THE HOARD!", "財宝！", "宝藏！"),
    ("THE WELL LIGHTS A RUNE", "井戸がルーンを一つ灯す", "古井点亮一个符文"),
    // Stage
    ("ENCORE: SPEAKERS 1500", "アンコール：スピーカー 1500", "返场：音箱 1500"),
    ("WORK UP THE CROWD", "会場を盛り上げろ", "点燃全场"),
    ("ENCORES:", "アンコール：", "返场次数："),
    ("Thank you, good night!", "ありがとう、おやすみ！", "谢谢大家，晚安！"),
    ("ENCORE!", "アンコール！", "返场！"),
    ("IN THE SPOTLIGHT", "スポットライト！", "聚光灯下"),
    // notices
    ("COMPOSING A PIECE...", "作曲中...", "正在作曲..."),
    ("G: PICK A GENRE", "G：ジャンルを選ぶ", "G：选择曲风"),
    ("FIRM", "鈍め", "迟钝"),
    ("NORMAL", "普通", "普通"),
    ("LIGHT", "敏感", "灵敏"),
    ("OFF", "オフ", "关闭"),
    ("REAL KNOCKS", "本体を叩く", "敲击机身"),
    ("NO SOUND PLAYER", "オーディオ再生ソフトがありません", "找不到音频播放器"),
    ("NEW PIECE", "新しい曲", "新曲目"),
];

pub fn find(english: &str) -> Option<(&'static str, &'static str)> {
    TEXTS.iter().find(|t| t.0 == english).map(|t| (t.1, t.2))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every source of the crate but this one: a new file is checked without being listed.
    fn sources() -> Vec<(String, String)> {
        let mut found: Vec<(String, String)> = std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src"))
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|x| x == "rs") && p.file_name().is_some_and(|n| n != "i18n.rs"))
            .map(|p| (p.file_name().unwrap().to_string_lossy().into_owned(), std::fs::read_to_string(&p).unwrap()))
            .collect();
        found.sort();
        found
    }

    /// The text between the quotes at the start of `s`, and what follows.
    fn literal(s: &str) -> Option<(&str, &str)> {
        let s = s.trim_start().strip_prefix('"')?;
        let end = s.find('"')?;
        Some((&s[..end], &s[end + 1..]))
    }

    #[test]
    fn every_text_of_the_game_has_its_japanese_and_chinese() {
        let (mut seen, mut missing, mut unread) = (0, Vec::new(), Vec::new());
        for (file, source) in sources() {
            // `p` is the short name of a closure that hands its two texts on to `pick_owned`, itself handing them to `pick`
            for call in [".pick(", ".pick_owned(", " p(", "(p("] {
                for (at, _) in source.match_indices(call) {
                    let rest = &source[at + call.len()..];
                    let english = literal(rest).and_then(|(_, rest)| rest.trim_start().strip_prefix(',').and_then(literal));
                    if let Some((english, _)) = english {
                        seen += 1;
                        if find(english).is_none() {
                            missing.push(english.to_owned());
                        }
                        continue;
                    }
                    // a text that cannot be read here would go untranslated without a word: only the hand-on may pass
                    let line = source[..at].lines().count();
                    let around: String = source.lines().skip(line.saturating_sub(2)).take(2).collect();
                    let hands_on = rest.trim_start().starts_with("fr, en)") && (around.contains("let p = ") || around.contains("fn pick_owned("));
                    if call.starts_with('.') && !hands_on {
                        unread.push(format!("{file}:{line}"));
                    }
                }
            }
        }
        assert!(seen > 90, "{seen}");
        assert!(unread.is_empty(), "a text is not two literals: {unread:#?}");
        assert!(missing.is_empty(), "{missing:#?}");
    }

    #[test]
    fn the_table_of_texts_is_clean() {
        for (i, t) in TEXTS.iter().enumerate() {
            assert!(!TEXTS[..i].iter().any(|u| u.0 == t.0), "twice: {}", t.0);
            for other in [t.1, t.2] {
                // the Latin fonts have Latin-1, the rest comes from the Asian font
                assert!(other.chars().all(|c| u32::from(c) < 256 || crate::cjk::is_wide(c)), "{other}");
            }
        }
    }
}
