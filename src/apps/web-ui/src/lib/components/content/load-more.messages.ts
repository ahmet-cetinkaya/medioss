import { defineMessages } from "../../i18n/message";

export const loadMoreMessages = defineMessages({
  loadMore: { en: "Load more", tr: "Daha fazla yükle" },
  loadMoreNamed: {
    en: "Load more: {name}",
    tr: "Daha fazla yükle: {name}",
  },
  tryAgain: { en: "Try again", tr: "Tekrar dene" },
  retryNamed: { en: "Try again: {name}", tr: "Tekrar dene: {name}" },
  endOfList: { en: "End of list", tr: "Listenin sonu" },
  loaded: {
    en: ({ count }: { count: number }) =>
      count === 1 ? "1 more item loaded" : `${count} more items loaded`,
    tr: ({ count }: { count: number }) => `${count} öğe daha yüklendi`,
  },
  loadFailed: {
    en: "Could not load more.",
    tr: "Devamı yüklenemedi.",
  },
});
