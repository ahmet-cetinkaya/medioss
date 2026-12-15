// Copy for the Articles reading screens and the admin Articles section.

import { defineMessages } from "../../i18n/message";

export const articlesMessages = defineMessages({
  allCategories: { en: "All", tr: "Tümü" },
  categoryLegend: { en: "Filter articles", tr: "Yazıları filtrele" },
  searchLabel: { en: "Search by title", tr: "Başlığa göre ara" },
  showFavorites: { en: "Favorites", tr: "Favoriler" },
  showAll: { en: "Show all", tr: "Tümünü göster" },
  // The name starts with the visible words, so voice control can reach it
  // (WCAG 2.5.3).
  showAllIn: {
    en: "Show all articles in {name}",
    tr: "Tümünü göster: {name}",
  },
  noFavoritesTitle: {
    en: "No favorite articles yet",
    tr: "Henüz favori yazı yok",
  },
  noFavoritesText: {
    en: "Tap the heart on an article to save it here.",
    tr: "Bir yazıyı buraya kaydetmek için yazıdaki kalbe dokunun.",
  },
  favorite: { en: "Favorite", tr: "Favori" },
  favoriteFailed: {
    en: "Could not update your favorite. Try again.",
    tr: "Favoriniz güncellenemedi. Yeniden deneyin.",
  },
  uncategorized: { en: "Uncategorized", tr: "Kategorisiz" },
  noArticlesTitle: { en: "No articles yet", tr: "Henüz yazı yok" },
  noArticlesText: {
    en: "Articles an admin publishes appear here.",
    tr: "Yöneticinin yayımladığı yazılar burada görünür.",
  },
  loadFailed: {
    en: "Could not load articles. Try again.",
    tr: "Yazılar yüklenemedi. Yeniden deneyin.",
  },
  articleLoadFailed: {
    en: "Could not load this article. Try again.",
    tr: "Bu yazı yüklenemedi. Yeniden deneyin.",
  },
  articleNotFoundTitle: { en: "Article not found", tr: "Yazı bulunamadı" },
  articleNotFoundText: {
    en: "This article does not exist or was removed.",
    tr: "Bu yazı mevcut değil ya da kaldırılmış.",
  },
  clearFilters: { en: "Show all articles", tr: "Tüm yazıları göster" },
  noMatchesTitle: { en: "No matching articles", tr: "Eşleşen yazı yok" },
  noMatchesText: {
    en: "Try another title or category.",
    tr: "Başka bir başlık veya kategori deneyin.",
  },
  categoryChipLabel: { en: "Category", tr: "Kategori" },
  backToArticles: { en: "Back to Articles", tr: "Yazılara dön" },
  missingMedia: {
    en: "This media is no longer available.",
    tr: "Bu medya artık mevcut değil.",
  },
  coverAlt: { en: "Cover image", tr: "Kapak görseli" },
  brokenMediaNotice: {
    en: "Some media in this article is no longer available.",
    tr: "Bu yazıdaki bazı medyalar artık mevcut değil.",
  },
});

export const articlesAdminMessages = defineMessages({
  categoriesHeading: { en: "Categories", tr: "Kategoriler" },
  articlesHeading: { en: "Articles", tr: "Yazılar" },
  addCategory: { en: "Add category", tr: "Kategori ekle" },
  addCategoryTitle: { en: "New article category", tr: "Yeni yazı kategorisi" },
  categoryName: { en: "Category name", tr: "Kategori adı" },
  renameCategoryTitle: {
    en: "Rename category",
    tr: "Kategoriyi yeniden adlandır",
  },
  deleteCategoryTitle: { en: "Delete category?", tr: "Kategori silinsin mi?" },
  deleteCategoryConsequence: {
    en: "Only a category with no articles can be deleted.",
    tr: "Yalnızca yazısı olmayan bir kategori silinebilir.",
  },
  deleteCategoryConfirm: { en: "Delete category", tr: "Kategoriyi sil" },
  noCategories: {
    en: "No categories yet. Add one before writing an article.",
    tr: "Henüz kategori yok. Yazı yazmadan önce bir tane ekleyin.",
  },
  categoryFilterNamed: { en: "{name} ({count})", tr: "{name} ({count})" },
  categoryActions: {
    en: "More actions for {name}",
    tr: "{name} için diğer eylemler",
  },
  newArticle: { en: "New article", tr: "Yeni yazı" },
  editArticle: { en: "Edit {title}", tr: "{title} yazısını düzenle" },
  editArticleItem: { en: "Edit", tr: "Düzenle" },
  articleActions: {
    en: "More actions for {title}",
    tr: "{title} için diğer eylemler",
  },
  deleteArticle: { en: "Delete article", tr: "Yazıyı sil" },
  deleteArticleTitle: { en: "Delete article?", tr: "Yazı silinsin mi?" },
  deleteArticleConsequence: {
    en: "The article and its uploaded media are removed for everyone.",
    tr: "Yazı ve yüklenen medyalar herkes için kaldırılır.",
  },
  noArticles: { en: "No articles yet.", tr: "Henüz yazı yok." },
  noArticlesFiltered: {
    en: "No articles in this category.",
    tr: "Bu kategoride yazı yok.",
  },
  titleLabel: { en: "Title", tr: "Başlık" },
  categoryLabel: { en: "Category", tr: "Kategori" },
  descriptionLabel: { en: "Description", tr: "Açıklama" },
  descriptionHint: {
    en: "A short summary shown under the title on cards and in the article. Optional.",
    tr: "Kartlarda ve yazıda başlığın altında görünen kısa bir özet. İsteğe bağlı.",
  },
  descriptionCount: { en: "{count} / {max}", tr: "{count} / {max}" },
  bodyLabel: { en: "Body (Markdown)", tr: "Metin (Markdown)" },
  previewHeading: { en: "Preview", tr: "Önizleme" },
  previewToggle: { en: "Preview", tr: "Önizleme" },
  formatToolbar: { en: "Text formatting", tr: "Metin biçimlendirme" },
  formatBold: { en: "Bold", tr: "Kalın" },
  formatItalic: { en: "Italic", tr: "İtalik" },
  formatHeading: { en: "Heading", tr: "Alt başlık" },
  formatLink: { en: "Link", tr: "Bağlantı" },
  formatList: { en: "Bulleted list", tr: "Madde işaretli liste" },
  formatQuote: { en: "Quote", tr: "Alıntı" },
  formatCode: { en: "Code", tr: "Kod" },
  coverLabel: { en: "Cover image", tr: "Kapak görseli" },
  removeCover: { en: "Remove cover", tr: "Kapağı kaldır" },
  insertImage: { en: "Insert image", tr: "Görsel ekle" },
  insertAudio: { en: "Insert audio", tr: "Ses ekle" },
  insertVideo: { en: "Insert video", tr: "Video ekle" },
  uploading: { en: "Uploading…", tr: "Yükleniyor…" },
  uploadFailed: {
    en: "Upload failed. Check the file type and size.",
    tr: "Yükleme başarısız. Dosya türünü ve boyutunu kontrol edin.",
  },
  saveFailed: {
    en: "Could not save the article. Check the title, category and media.",
    tr: "Yazı kaydedilemedi. Başlığı, kategoriyi ve medyayı kontrol edin.",
  },
  saved: { en: "Article saved", tr: "Yazı kaydedildi" },
  deleted: { en: "Article deleted", tr: "Yazı silindi" },
  categoryAdded: { en: "Added {name}", tr: "{name} eklendi" },
  categoryDeleted: { en: "Deleted {name}", tr: "{name} silindi" },
  back: { en: "Back to list", tr: "Listeye dön" },
});
