/// 文言ファイルを 1 か所にまとめるため、翻訳は呼び出し元のクレートが行う
pub trait Translator {
    fn translate(&self, key: &str) -> String;
}
