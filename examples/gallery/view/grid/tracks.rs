//! 音乐库演示数据。每个窗口持有独立副本，曲目在原始列表中的位置不随视图变化。

use gpui_kit::SharedString;
use std::cmp::Ordering;

#[cfg(test)]
#[path = "tracks/tests.rs"]
mod tests;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Track {
    pub(super) marked: Option<bool>,
    pub(super) title: SharedString,
    pub(super) artist: SharedString,
    pub(super) album: SharedString,
    pub(super) genre: SharedString,
    pub(super) seconds: u16,
    pub(super) year: u16,
}

impl Track {
    pub(super) fn draft(number: usize) -> Self {
        Self {
            title: format!("新曲目 {number}").into(),
            ..track(
                "新曲目",
                "未知艺人",
                "未收录",
                "流行",
                180,
                jiff::ZonedDateTime::now().year() as u16,
            )
        }
    }

    pub(super) fn text(&self, key: &str) -> SharedString {
        match key {
            "title" => self.title.clone(),
            "artist" => self.artist.clone(),
            "album" => self.album.clone(),
            "genre" => self.genre.clone(),
            "duration" => format!("{}:{:02}", self.seconds / 60, self.seconds % 60).into(),
            "year" => self.year.to_string().into(),
            "marked" => match self.marked {
                Some(true) => "已勾选",
                Some(false) => "未勾选",
                None => "待确定",
            }
            .into(),
            _ => unreachable!("未知列"),
        }
    }

    pub(super) fn compare(&self, other: &Self, key: &str) -> Ordering {
        match key {
            "duration" => self.seconds.cmp(&other.seconds),
            "year" => self.year.cmp(&other.year),
            _ => self.text(key).cmp(&other.text(key)),
        }
    }

    /// 调用方在每次搜索变更时统一把查询转换为小写。
    pub(super) fn matches(&self, query: &str) -> bool {
        query.is_empty()
            || [&self.title, &self.artist, &self.album, &self.genre]
                .into_iter()
                .any(|field| field.to_lowercase().contains(query))
    }

    /// 先校验后赋值。显示、搜索、排序和分组始终读取最后一次成功提交的内容。
    pub(super) fn edit(&mut self, key: &str, value: &str) -> Result<(), &'static str> {
        let value = value.trim();
        if value.is_empty() {
            return Err("内容不能为空");
        }
        match key {
            "duration" => self.seconds = parse_duration(value)?,
            "year" => {
                let year = value
                    .parse::<u16>()
                    .ok()
                    .filter(|year| value.len() == 4 && (1000..=9999).contains(year));
                self.year = year.ok_or("请输入四位年份（1000–9999）")?;
            }
            _ => {
                let field = match key {
                    "title" => &mut self.title,
                    "artist" => &mut self.artist,
                    "album" => &mut self.album,
                    "genre" => &mut self.genre,
                    _ => return Err("未知列"),
                };
                if value.chars().nth(80).is_some() {
                    return Err("最多输入 80 个字符");
                }
                if value.chars().any(char::is_control) {
                    return Err("请输入单行文字");
                }
                *field = value.to_owned().into();
            }
        }
        Ok(())
    }
}

fn parse_duration(value: &str) -> Result<u16, &'static str> {
    const FORMAT: &str = "请按分:秒输入时长，例如 3:05";
    const RANGE: &str = "时长应在 0:01 到 1092:15 之间";
    let (minutes, seconds) = value.split_once(':').ok_or(FORMAT)?;
    if minutes.is_empty()
        || seconds.len() != 2
        || !minutes
            .bytes()
            .chain(seconds.bytes())
            .all(|b| b.is_ascii_digit())
    {
        return Err(FORMAT);
    }
    let minutes = minutes.parse::<u16>().map_err(|_| RANGE)?;
    let seconds = seconds.parse::<u16>().map_err(|_| FORMAT)?;
    if seconds >= 60 {
        return Err("秒数应在 00 到 59 之间");
    }
    minutes
        .checked_mul(60)
        .and_then(|total| total.checked_add(seconds))
        .filter(|total| *total > 0)
        .ok_or(RANGE)
}

fn track(
    title: &'static str,
    artist: &'static str,
    album: &'static str,
    genre: &'static str,
    seconds: u16,
    year: u16,
) -> Track {
    Track {
        marked: Some(false),
        title: title.into(),
        artist: artist.into(),
        album: album.into(),
        genre: genre.into(),
        seconds,
        year,
    }
}

pub(super) fn tracks() -> Vec<Track> {
    vec![
        track("潮汐", "许澄", "岛屿来信", "流行", 312, 2025),
        track("风穿过麦田", "原野乐队", "南方公路", "民谣", 238, 2024),
        track("夜航", "Blue Echo", "霓虹之外", "电子", 205, 2023),
        track("雪松", "周晴", "远山", "古典", 278, 2022),
        track("慢半拍", "苏禾三重奏", "星期六的午后", "爵士", 246, 2026),
        track("港湾", "许澄", "岛屿来信", "流行", 189, 2025),
        track("流明", "Nova Lab", "引力", "电子", 201, 2026),
        track("长夜列车", "原野乐队", "南方公路", "民谣", 396, 2024),
        track("树影", "周晴", "远山", "古典", 185, 2022),
        track("晚风邮局", "陈鹿", "城市切片", "流行", 237, 2024),
        track("回声谷", "Blue Echo", "霓虹之外", "电子", 262, 2023),
        track("即兴曲 07", "苏禾三重奏", "星期六的午后", "爵士", 288, 2026),
        track("旧地图", "陈鹿", "城市切片", "流行", 209, 2024),
        track("无重力", "Nova Lab", "引力", "电子", 228, 2026),
        track("雨停以前", "苏禾三重奏", "星期六的午后", "爵士", 295, 2026),
        track("日光车站", "原野乐队", "南方公路", "民谣", 216, 2024),
        track("留白", "周晴", "远山", "古典", 123, 2022),
        track("旧码头", "许澄", "岛屿来信", "流行", 230, 2025),
        track("环形路口", "陈鹿", "城市切片", "流行", 250, 2024),
        track("微光", "Blue Echo", "霓虹之外", "电子", 223, 2023),
    ]
}
