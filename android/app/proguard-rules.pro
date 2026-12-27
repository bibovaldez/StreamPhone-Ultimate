# Keep ZXing Embedded QR scanner activities & camera helpers used via reflection/XML.
-keep class com.journeyapps.barcodescanner.** { *; }
-keep class com.google.zxing.** { *; }
-dontwarn com.google.zxing.**
-dontwarn com.journeyapps.barcodescanner.**

# Keep MainActivity entry points.
-keep class app.streamphone.MainActivity { *; }
