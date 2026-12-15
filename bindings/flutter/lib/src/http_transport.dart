import 'dart:async';
import 'dart:typed_data';

import 'package:http/http.dart' as http;

import 'rust/api/types.dart' show TransportRequest, TransportResponse;

/// Default HTTP transport backed by `package:http`: one connection pool per
/// wallet, closed with it.
///
/// Enforces [TransportRequest.timeoutMs] across the full request and body read,
/// enforces [TransportRequest.maxResponseBytes], and reports body read failures
/// after a response status arrived as [TransportResponseLost] so callers never
/// blindly retry a proof or submission request.
class HttpTransport {
  HttpTransport({http.Client? client, this.followRedirects = true})
    : _client = client ?? http.Client();

  final http.Client _client;

  /// Disable for authenticated proxies to avoid forwarding credentials on redirects.
  final bool followRedirects;

  Future<TransportResponse> send(TransportRequest request) async {
    final ended = Completer<void>();
    try {
      return await _send(request, ended.future);
    } finally {
      ended.complete();
    }
  }

  Future<TransportResponse> _send(
    TransportRequest request,
    Future<void> ended,
  ) async {
    final outgoing =
        http.AbortableRequest(
            request.method,
            Uri.parse(request.url),
            abortTrigger: ended,
          )
          ..followRedirects = followRedirects
          ..headers.addAll(request.headers)
          ..bodyBytes = request.body;
    final deadline = Duration(milliseconds: request.timeoutMs);
    final clock = Stopwatch()..start();
    Duration wait() {
      final left = deadline - clock.elapsed;
      return left.isNegative ? Duration.zero : left;
    }

    final response = await _client.send(outgoing).timeout(wait());
    final limit = request.maxResponseBytes;
    if (limit != null && (response.contentLength ?? 0) > limit) {
      unawaited(response.stream.listen(null).cancel());
      throw _TooLarge(limit);
    }
    final body = BytesBuilder(copy: false);
    var received = 0;
    final chunks = StreamIterator(response.stream);
    try {
      while (await chunks.moveNext().timeout(wait())) {
        final chunk = chunks.current;
        received += chunk.length;
        if (limit != null && received > limit) throw _TooLarge(limit);
        body.add(chunk);
      }
    } on _TooLarge {
      unawaited(chunks.cancel());
      rethrow;
    } catch (error) {
      unawaited(chunks.cancel());
      throw TransportResponseLost(response.statusCode, error);
    }
    return TransportResponse(
      status: response.statusCode,
      headers: response.headers,
      body: body.takeBytes(),
    );
  }

  void close() => _client.close();
}

/// Thrown when an HTTP response status arrived but the body could not be read.
class TransportResponseLost implements Exception {
  const TransportResponseLost(this.status, this.cause);

  final int status;
  final Object cause;

  @override
  String toString() => 'response body lost after status $status: $cause';
}

/// `https`, or `http` targeting loopback.
bool isSecureUrl(String url) {
  final uri = Uri.tryParse(url);
  return uri != null &&
      (uri.scheme == 'https' ||
          (uri.scheme == 'http' &&
              const {'localhost', '127.0.0.1', '::1'}.contains(uri.host)));
}

class _TooLarge implements Exception {
  const _TooLarge(this.limit);

  final int limit;

  @override
  String toString() => 'response body exceeds $limit bytes';
}
