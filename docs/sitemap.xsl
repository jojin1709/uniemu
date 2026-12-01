<?xml version="1.0" encoding="UTF-8"?>
<xsl:stylesheet version="2.0"
  xmlns:xsl="http://www.w3.org/1999/XSL/Transform"
  xmlns:s="http://www.sitemaps.org/schemas/sitemap/0.9">
  <xsl:output method="html" version="1.0" encoding="UTF-8" indent="yes"/>
  <xsl:template match="/">
    <html lang="en">
      <head>
        <meta charset="utf-8"/>
        <meta name="viewport" content="width=device-width, initial-scale=1"/>
        <title>UniEmu — XML Sitemap</title>
        <style>
          body { font-family: Inter, system-ui, -apple-system, sans-serif; background: #fbfaf7; color: #111827; margin: 0; padding: 3rem 1.5rem; }
          .wrap { max-width: 820px; margin: 0 auto; }
          h1 { margin: 0 0 .5rem; font-size: 1.75rem; }
          p { margin: 0 0 1.5rem; color: #57534e; }
          table { width: 100%; border-collapse: collapse; background: #fff; border: 1px solid rgba(0,0,0,.08); border-radius: 12px; overflow: hidden; }
          th, td { text-align: left; padding: .85rem 1rem; border-bottom: 1px solid rgba(0,0,0,.06); font-size: .95rem; }
          th { background: #f5f5f4; font-weight: 600; color: #44403c; }
          tr:last-child td { border-bottom: none; }
          a { color: #214fc4; text-decoration: none; font-weight: 500; }
          a:hover { text-decoration: underline; }
        </style>
      </head>
      <body>
        <div class="wrap">
          <h1>UniEmu Sitemap</h1>
          <p>Indexed pages for <strong>jojin1709.github.io/uniemu</strong> (<xsl:value-of select="count(s:urlset/s:url)"/> URLs).</p>
          <table>
            <thead>
              <tr>
                <th>URL</th>
                <th>Change Frequency</th>
                <th>Priority</th>
              </tr>
            </thead>
            <tbody>
              <xsl:for-each select="s:urlset/s:url">
                <tr>
                  <td><a href="{s:loc}"><xsl:value-of select="s:loc"/></a></td>
                  <td><xsl:value-of select="s:changefreq"/></td>
                  <td><xsl:value-of select="s:priority"/></td>
                </tr>
              </xsl:for-each>
            </tbody>
          </table>
        </div>
      </body>
    </html>
  </xsl:template>
</xsl:stylesheet>
