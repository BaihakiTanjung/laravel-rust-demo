FROM composer:2 AS vendor
RUN composer create-project laravel/laravel /app --no-interaction --prefer-dist --no-scripts

FROM php:8.4-cli
WORKDIR /app
COPY --from=vendor /app /app
RUN cp .env.example .env \
 && sed -i 's/^SESSION_DRIVER=.*/SESSION_DRIVER=file/' .env \
 && sed -i 's/^CACHE_STORE=.*/CACHE_STORE=file/' .env \
 && sed -i 's/^QUEUE_CONNECTION=.*/QUEUE_CONNECTION=sync/' .env \
 && sed -i 's/^DB_CONNECTION=.*/DB_CONNECTION=sqlite/' .env \
 && sed -i 's/^LOG_CHANNEL=.*/LOG_CHANNEL=stderr/' .env \
 && touch database/database.sqlite \
 && php artisan key:generate --force \
 && mkdir -p storage/framework/{cache,sessions,views} storage/logs bootstrap/cache
ENV APP_ENV=production APP_DEBUG=false
EXPOSE 8000
HEALTHCHECK --interval=15s --timeout=5s --start-period=20s \
  CMD php -r '$c=@file_get_contents("http://127.0.0.1:8000/");exit($c?0:1);'
CMD ["php","artisan","serve","--host=0.0.0.0","--port=8000"]
