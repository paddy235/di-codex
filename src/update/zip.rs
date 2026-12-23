//! 最小可用 ZIP 读取器（只支持 stored / deflate，够解自更新包）。
//!
//! 解析顺序：先找 End of Central Directory，再按中心目录逐条拿
//! 「压缩方法 / 压缩后大小 / 本地头偏移」，然后跳本地头读数据。
//! 不支持 zip64、加密、分卷 —— 我们的发布包自己打，不会用到。

use std::io::Read;

#[derive(Clone, Debug)]
pub struct ZipEntry {
    pub name: String,
    pub method: u16,
    pub compressed_size: u64,
    pub uncompressed_size: u64,
    pub crc32: u32,
    local_offset: u64,
}

pub struct ZipArchive<'a> {
    data: &'a [u8],
    pub entries: Vec<ZipEntry>,
}

fn u16_at(d: &[u8], off: usize) -> Option<u16> {
    if off + 2 > d.len() {
        return None;
    }
    Some(u16::from_le_bytes([d[off], d[off + 1]]))
}

fn u32_at(d: &[u8], off: usize) -> Option<u32> {
    if off + 4 > d.len() {
        return None;
    }
    Some(u32::from_le_bytes([
        d[off],
        d[off + 1],
        d[off + 2],
        d[off + 3],
    ]))
}

fn u64_at(d: &[u8], off: usize) -> Option<u64> {
    if off + 8 > d.len() {
        return None;
    }
    let mut b = [0u8; 8];
    b.copy_from_slice(&d[off..off + 8]);
    Some(u64::from_le_bytes(b))
}

impl<'a> ZipArchive<'a> {
    /// 解析整个压缩包的目录。出错一律给中文可读原因。
    pub fn new(data: &'a [u8]) -> Result<Self, String> {
        if data.len() < 22 {
            return Err("升级包太小，不是有效 zip".into());
        }
        // EOCD 签名 0x06054b50，可能带最长 65535 字节注释，从后往前找。
        let mut eocd = None;
        let start = data.len().saturating_sub(22 + 0xffff);
        for i in (start..=data.len() - 22).rev() {
            if u32_at(data, i) == Some(0x0605_4b50) {
                eocd = Some(i);
                break;
            }
        }
        let eocd = eocd.ok_or_else(|| "升级包里找不到 zip 目录（EOCD）".to_string())?;

        let total = u16_at(data, eocd + 10).ok_or("zip 目录损坏")? as usize;
        let cd_size = u32_at(data, eocd + 12).ok_or("zip 目录损坏")? as usize;
        let cd_off = u32_at(data, eocd + 16).ok_or("zip 目录损坏")? as usize;
        if cd_off + cd_size > data.len() {
            return Err("zip 目录越界，包可能被截断".into());
        }
        if total == 0xffff || cd_off == 0xffff_ffff {
            return Err("不支持 zip64 升级包".into());
        }

        let mut entries = Vec::with_capacity(total);
        let mut p = cd_off;
        for _ in 0..total {
            if u32_at(data, p) != Some(0x0201_4b50) {
                return Err("zip 中心目录签名不对".into());
            }
            let method = u16_at(data, p + 10).ok_or("zip 目录损坏")?;
            let crc32 = u32_at(data, p + 16).ok_or("zip 目录损坏")?;
            let csize = u32_at(data, p + 20).ok_or("zip 目录损坏")? as u64;
            let usize_ = u32_at(data, p + 24).ok_or("zip 目录损坏")? as u64;
            let nlen = u16_at(data, p + 28).ok_or("zip 目录损坏")? as usize;
            let elen = u16_at(data, p + 30).ok_or("zip 目录损坏")? as usize;
            let clen = u16_at(data, p + 32).ok_or("zip 目录损坏")? as usize;
            let loff = u32_at(data, p + 42).ok_or("zip 目录损坏")? as u64;
            let name_start = p + 46;
            if name_start + nlen > data.len() {
                return Err("zip 文件名越界".into());
            }
            // 文件名按 UTF-8 解，非法字节用 lossy 兜底（发布包都是 ASCII/UTF-8）。
            let name = String::from_utf8_lossy(&data[name_start..name_start + nlen]).to_string();
            entries.push(ZipEntry {
                name,
                method,
                compressed_size: csize,
                uncompressed_size: usize_,
                crc32,
                local_offset: loff,
            });
            p = name_start + nlen + elen + clen;
        }
        Ok(Self { data, entries })
    }

    /// 解出一条数据的原始字节。
    pub fn read(&self, e: &ZipEntry) -> Result<Vec<u8>, String> {
        let lo = e.local_offset as usize;
        if u32_at(self.data, lo) != Some(0x0403_4b50) {
            return Err(format!("{}: 本地文件头损坏", e.name));
        }
        let nlen = u16_at(self.data, lo + 26).ok_or("zip 本地头损坏")? as usize;
        let elen = u16_at(self.data, lo + 28).ok_or("zip 本地头损坏")? as usize;
        let data_start = lo + 30 + nlen + elen;
        let data_end = data_start + e.compressed_size as usize;
        if data_end > self.data.len() {
            return Err(format!("{}: 数据越界", e.name));
        }
        let raw = &self.data[data_start..data_end];

        let out = match e.method {
            0 => raw.to_vec(),
            8 => {
                let mut d = flate2::read::DeflateDecoder::new(raw);
                let mut out = Vec::with_capacity(e.uncompressed_size as usize);
                d.read_to_end(&mut out)
                    .map_err(|err| format!("{}: 解压失败 {err}", e.name))?;
                out
            }
            m => return Err(format!("{}: 不支持的压缩方式 {m}（仅 stored/deflate）", e.name)),
        };
        if out.len() as u64 != e.uncompressed_size {
            return Err(format!(
                "{}: 解压后 {} 字节，与目录声明 {} 不符",
                e.name,
                out.len(),
                e.uncompressed_size
            ));
        }
        if crc32fast::hash(&out) != e.crc32 {
            return Err(format!("{}: CRC 校验失败", e.name));
        }
        Ok(out)
    }
}
